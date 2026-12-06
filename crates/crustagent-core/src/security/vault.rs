use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use zeroize::Zeroizing;

use crate::brain::BrainPaths;
use crate::error::{CoreError, CoreResult};
pub use crate::security::hybrid_store::HybridSecretStore;
use crate::security::keyring::{ApiKey, ApiKeyStatus, KeyringBackendKind, VaultUnlockMode};
use crate::security::redactor::Redactor;
use crate::security::vault_crypto::{
    atomic_write_0600, backend_for_mode, decrypt_with_key, derive_local_key,
    derive_passphrase_key, encrypt_with_key, random_bytes, reject_symlink, wipe_and_remove,
    Argon2ParamsMeta, VaultEnvelope, ARGON2_M_COST_KIB, ARGON2_P_COST, ARGON2_T_COST,
    MAX_PASSPHRASE_LEN, MIN_PASSPHRASE_LEN, VAULT_VERSION,
};

/// Encrypted local fallback vault (`~/.crustagent/vault.enc`, mode `0600`) for headless,
/// webtop, container, and proot environments where no OS Secret Service exists.
/// Supports both Passphrase-Locked (Argon2id + AES-256-GCM) and Auto-Unlocked
/// (AES-256-GCM + `0600` local keyfile) modes.
pub struct EncryptedVaultStore {
    vault_path: PathBuf,
    keyfile_path: PathBuf,
    redactor: Arc<Redactor>,
    cache: RwLock<Option<(ApiKey, VaultUnlockMode)>>,
}

impl EncryptedVaultStore {
    pub fn new(vault_path: PathBuf, keyfile_path: PathBuf, redactor: Arc<Redactor>) -> Self {
        Self {
            vault_path,
            keyfile_path,
            redactor,
            cache: RwLock::new(None),
        }
    }

    pub fn from_brain_paths(paths: &BrainPaths, redactor: Arc<Redactor>) -> Self {
        Self::new(paths.vault_path(), paths.vault_key_path(), redactor)
    }

    pub fn vault_exists(&self) -> bool {
        self.vault_path.exists()
    }

    fn read_envelope(&self) -> CoreResult<Option<VaultEnvelope>> {
        if !self.vault_path.exists() {
            return Ok(None);
        }
        reject_symlink(&self.vault_path)?;
        let raw = fs::read_to_string(&self.vault_path)?;
        let env: VaultEnvelope = serde_json::from_str(&raw).map_err(|_| {
            CoreError::Validation("Encrypted vault file is malformed or corrupted.".into())
        })?;
        if env.version != VAULT_VERSION {
            return Err(CoreError::Validation(format!(
                "Unsupported encrypted vault version {}",
                env.version
            )));
        }
        Ok(Some(env))
    }

    fn read_or_create_local_master_key(&self, create_if_missing: bool) -> CoreResult<Zeroizing<Vec<u8>>> {
        if self.keyfile_path.exists() {
            reject_symlink(&self.keyfile_path)?;
            let raw = Zeroizing::new(fs::read_to_string(&self.keyfile_path)?);
            let decoded = B64
                .decode(raw.trim())
                .map_err(|_| CoreError::Validation("Local vault keyfile is corrupted.".into()))?;
            if decoded.len() != 32 {
                return Err(CoreError::Validation("Local vault keyfile has invalid length.".into()));
            }
            return Ok(Zeroizing::new(decoded));
        }
        if !create_if_missing {
            return Err(CoreError::Validation(
                "Local vault keyfile (~/.crustagent/.vault.key) is missing.".into(),
            ));
        }
        let fresh = Zeroizing::new(random_bytes::<32>()?);
        let encoded = Zeroizing::new(B64.encode(*fresh));
        atomic_write_0600(&self.keyfile_path, encoded.as_bytes())?;
        Ok(Zeroizing::new(fresh.to_vec()))
    }

    pub async fn save_key(
        &self,
        key: ApiKey,
        mode: VaultUnlockMode,
        passphrase: Option<Zeroizing<String>>,
        os_keyring_available: bool,
    ) -> CoreResult<ApiKeyStatus> {
        let salt = random_bytes::<16>()?;
        let nonce = random_bytes::<12>()?;
        let pt = Zeroizing::new(key.expose().as_bytes().to_vec());

        let (envelope, remove_keyfile) = match mode {
            VaultUnlockMode::Passphrase => {
                let pass = passphrase.ok_or_else(|| {
                    CoreError::Validation(
                        "A vault passphrase is required for Passphrase-Locked mode.".into(),
                    )
                })?;
                if pass.chars().count() < MIN_PASSPHRASE_LEN {
                    return Err(CoreError::Validation(format!(
                        "Vault passphrase must be at least {MIN_PASSPHRASE_LEN} characters."
                    )));
                }
                if pass.len() > MAX_PASSPHRASE_LEN {
                    return Err(CoreError::Validation(
                        "Vault passphrase exceeds maximum length.".into(),
                    ));
                }

                let ct = tokio::task::spawn_blocking(move || -> CoreResult<Vec<u8>> {
                    let aes_key = derive_passphrase_key(
                        pass.as_bytes(),
                        &salt,
                        ARGON2_M_COST_KIB,
                        ARGON2_T_COST,
                        ARGON2_P_COST,
                    )?;
                    encrypt_with_key(&aes_key, &nonce, &pt, VaultUnlockMode::Passphrase)
                })
                .await
                .map_err(|e| CoreError::Internal(format!("vault encrypt task join error: {e}")))??;

                let env = VaultEnvelope {
                    version: VAULT_VERSION,
                    mode: VaultUnlockMode::Passphrase,
                    kdf: Some(Argon2ParamsMeta {
                        algorithm: "argon2id".into(),
                        m_cost_kib: ARGON2_M_COST_KIB,
                        t_cost: ARGON2_T_COST,
                        p_cost: ARGON2_P_COST,
                    }),
                    salt_b64: B64.encode(salt),
                    nonce_b64: B64.encode(nonce),
                    ciphertext_b64: B64.encode(ct),
                };
                (env, true)
            }
            VaultUnlockMode::AutoLocal => {
                let master = self.read_or_create_local_master_key(true)?;
                let aes_key = derive_local_key(&master, &salt);
                let ct = encrypt_with_key(&aes_key, &nonce, &pt, VaultUnlockMode::AutoLocal)?;
                let env = VaultEnvelope {
                    version: VAULT_VERSION,
                    mode: VaultUnlockMode::AutoLocal,
                    kdf: None,
                    salt_b64: B64.encode(salt),
                    nonce_b64: B64.encode(nonce),
                    ciphertext_b64: B64.encode(ct),
                };
                (env, false)
            }
        };

        let json = serde_json::to_vec_pretty(&envelope)?;
        atomic_write_0600(&self.vault_path, &json)?;
        if remove_keyfile {
            let _ = wipe_and_remove(&self.keyfile_path);
        }

        let masked = key.masked_tail();
        self.redactor.set_active_secret(Some(key.expose()));
        if let Ok(mut guard) = self.cache.write() {
            *guard = Some((key, mode));
        }

        Ok(ApiKeyStatus {
            configured: true,
            locked: false,
            masked_tail: Some(masked),
            backend: backend_for_mode(mode),
            os_keyring_available,
            diagnostic: None,
        })
    }

    pub async fn unlock(
        &self,
        passphrase: Zeroizing<String>,
        os_keyring_available: bool,
    ) -> CoreResult<ApiKeyStatus> {
        let env = self.read_envelope()?.ok_or(CoreError::ApiKeyMissing)?;
        if env.mode != VaultUnlockMode::Passphrase {
            let _ = self.get_api_key().await?;
            return Ok(self.status(os_keyring_available));
        }
        let kdf = env.kdf.ok_or_else(|| {
            CoreError::Validation("Vault KDF metadata missing for passphrase mode.".into())
        })?;
        let salt = B64
            .decode(&env.salt_b64)
            .map_err(|_| CoreError::Validation("Corrupt vault salt.".into()))?;
        let nonce = B64
            .decode(&env.nonce_b64)
            .map_err(|_| CoreError::Validation("Corrupt vault nonce.".into()))?;
        let ct = B64
            .decode(&env.ciphertext_b64)
            .map_err(|_| CoreError::Validation("Corrupt vault ciphertext.".into()))?;

        let pt = tokio::task::spawn_blocking(move || -> CoreResult<Zeroizing<Vec<u8>>> {
            let aes_key = derive_passphrase_key(
                passphrase.as_bytes(),
                &salt,
                kdf.m_cost_kib,
                kdf.t_cost,
                kdf.p_cost,
            )?;
            decrypt_with_key(&aes_key, &nonce, &ct, VaultUnlockMode::Passphrase)
        })
        .await
        .map_err(|e| CoreError::Internal(format!("vault unlock task join error: {e}")))??;

        let raw_str = Zeroizing::new(String::from_utf8(pt.to_vec()).map_err(|_| {
            CoreError::Validation("Decrypted vault payload is not valid UTF-8.".into())
        })?);
        let key = ApiKey::parse(raw_str)?;
        let masked = key.masked_tail();
        self.redactor.set_active_secret(Some(key.expose()));
        if let Ok(mut guard) = self.cache.write() {
            *guard = Some((key, VaultUnlockMode::Passphrase));
        }

        Ok(ApiKeyStatus {
            configured: true,
            locked: false,
            masked_tail: Some(masked),
            backend: KeyringBackendKind::EncryptedVaultPassphrase,
            os_keyring_available,
            diagnostic: None,
        })
    }

    pub fn lock(&self, os_keyring_available: bool) -> ApiKeyStatus {
        self.redactor.set_active_secret(None);
        if let Ok(mut guard) = self.cache.write() {
            *guard = None;
        }
        self.status(os_keyring_available)
    }

    fn decrypt_auto_local(&self, env: &VaultEnvelope) -> CoreResult<ApiKey> {
        let salt = B64
            .decode(&env.salt_b64)
            .map_err(|_| CoreError::Validation("Corrupt vault salt.".into()))?;
        let nonce = B64
            .decode(&env.nonce_b64)
            .map_err(|_| CoreError::Validation("Corrupt vault nonce.".into()))?;
        let ct = B64
            .decode(&env.ciphertext_b64)
            .map_err(|_| CoreError::Validation("Corrupt vault ciphertext.".into()))?;
        let master = self.read_or_create_local_master_key(false)?;
        let aes_key = derive_local_key(&master, &salt);
        let pt = decrypt_with_key(&aes_key, &nonce, &ct, VaultUnlockMode::AutoLocal)?;
        let raw_str = Zeroizing::new(String::from_utf8(pt.to_vec()).map_err(|_| {
            CoreError::Validation("Decrypted vault payload is not valid UTF-8.".into())
        })?);
        let key = ApiKey::parse(raw_str)?;
        self.redactor.set_active_secret(Some(key.expose()));
        if let Ok(mut guard) = self.cache.write() {
            *guard = Some((key.clone(), VaultUnlockMode::AutoLocal));
        }
        Ok(key)
    }

    pub async fn get_api_key(&self) -> CoreResult<Option<ApiKey>> {
        if let Ok(guard) = self.cache.read() {
            if let Some((cached, _)) = guard.as_ref() {
                return Ok(Some(cached.clone()));
            }
        }
        let Some(env) = self.read_envelope()? else {
            return Ok(None);
        };
        match env.mode {
            VaultUnlockMode::Passphrase => Err(CoreError::VaultLocked),
            VaultUnlockMode::AutoLocal => Ok(Some(self.decrypt_auto_local(&env)?)),
        }
    }

    pub fn delete(&self) -> CoreResult<()> {
        self.redactor.set_active_secret(None);
        if let Ok(mut guard) = self.cache.write() {
            *guard = None;
        }
        wipe_and_remove(&self.vault_path)?;
        wipe_and_remove(&self.keyfile_path)?;
        Ok(())
    }

    pub fn status(&self, os_keyring_available: bool) -> ApiKeyStatus {
        if let Ok(guard) = self.cache.read() {
            if let Some((key, mode)) = guard.as_ref() {
                return ApiKeyStatus {
                    configured: true,
                    locked: false,
                    masked_tail: Some(key.masked_tail()),
                    backend: backend_for_mode(*mode),
                    os_keyring_available,
                    diagnostic: None,
                };
            }
        }

        match self.read_envelope() {
            Ok(Some(env)) => match env.mode {
                VaultUnlockMode::Passphrase => ApiKeyStatus {
                    configured: true,
                    locked: true,
                    masked_tail: None,
                    backend: KeyringBackendKind::EncryptedVaultPassphrase,
                    os_keyring_available,
                    diagnostic: None,
                },
                VaultUnlockMode::AutoLocal => match self.decrypt_auto_local(&env) {
                    Ok(key) => ApiKeyStatus {
                        configured: true,
                        locked: false,
                        masked_tail: Some(key.masked_tail()),
                        backend: KeyringBackendKind::EncryptedVaultAuto,
                        os_keyring_available,
                        diagnostic: None,
                    },
                    Err(e) => ApiKeyStatus {
                        configured: true,
                        locked: true,
                        masked_tail: None,
                        backend: KeyringBackendKind::EncryptedVaultAuto,
                        os_keyring_available,
                        diagnostic: Some(self.redactor.redact(&e.to_string())),
                    },
                },
            },
            Ok(None) => ApiKeyStatus {
                configured: false,
                locked: false,
                masked_tail: None,
                backend: if os_keyring_available {
                    KeyringBackendKind::OsKeyring
                } else {
                    KeyringBackendKind::Unavailable
                },
                os_keyring_available,
                diagnostic: None,
            },
            Err(e) => ApiKeyStatus {
                configured: false,
                locked: false,
                masked_tail: None,
                backend: KeyringBackendKind::Unavailable,
                os_keyring_available,
                diagnostic: Some(self.redactor.redact(&e.to_string())),
            },
        }
    }

    pub fn clear_files_and_cache(&self) {
        let _ = wipe_and_remove(&self.vault_path);
        let _ = wipe_and_remove(&self.keyfile_path);
        if let Ok(mut g) = self.cache.write() {
            *g = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn mk_vault() -> (TempDir, EncryptedVaultStore, Arc<Redactor>) {
        let tmp = TempDir::new().unwrap();
        let redactor = Arc::new(Redactor::new());
        let vault = EncryptedVaultStore::new(
            tmp.path().join("vault.enc"),
            tmp.path().join(".vault.key"),
            redactor.clone(),
        );
        (tmp, vault, redactor)
    }

    #[tokio::test]
    async fn passphrase_vault_encrypt_lock_unlock_and_reject_wrong_passphrase() {
        let (tmp, vault, redactor) = mk_vault();
        let key = ApiKey::parse(Zeroizing::new("sk-or-v1-supersecret9876".into())).unwrap();

        let st = vault
            .save_key(
                key,
                VaultUnlockMode::Passphrase,
                Some(Zeroizing::new("correct-horse-battery".into())),
                false,
            )
            .await
            .unwrap();
        assert!(st.configured && !st.locked);
        assert_eq!(st.backend, KeyringBackendKind::EncryptedVaultPassphrase);
        assert_eq!(st.masked_tail.as_deref(), Some("sk-or-••••9876"));
        assert!(!tmp.path().join(".vault.key").exists());

        let raw_disk = fs::read_to_string(tmp.path().join("vault.enc")).unwrap();
        assert!(!raw_disk.contains("supersecret"));
        assert!(!raw_disk.contains("9876"));

        let locked = vault.lock(false);
        assert!(locked.configured && locked.locked);
        assert!(locked.masked_tail.is_none());
        assert!(matches!(vault.get_api_key().await, Err(CoreError::VaultLocked)));

        assert!(vault
            .unlock(Zeroizing::new("wrong-passphrase-123".into()), false)
            .await
            .is_err());

        let unlocked = vault
            .unlock(Zeroizing::new("correct-horse-battery".into()), false)
            .await
            .unwrap();
        assert!(unlocked.configured && !unlocked.locked);
        assert_eq!(unlocked.masked_tail.as_deref(), Some("sk-or-••••9876"));
        assert_eq!(
            redactor.redact("leaked sk-or-v1-supersecret9876"),
            "leaked [REDACTED]"
        );
    }

    #[tokio::test]
    async fn auto_local_vault_auto_unlocks_on_cold_restart_and_wipes_keyfile_on_switch() {
        let (tmp, vault, redactor) = mk_vault();
        let key = ApiKey::parse(Zeroizing::new("sk-or-v1-autolocalkey4321".into())).unwrap();

        let st = vault
            .save_key(key, VaultUnlockMode::AutoLocal, None, false)
            .await
            .unwrap();
        assert!(st.configured && !st.locked);
        assert_eq!(st.backend, KeyringBackendKind::EncryptedVaultAuto);
        assert!(tmp.path().join(".vault.key").exists());

        let fresh = EncryptedVaultStore::new(
            tmp.path().join("vault.enc"),
            tmp.path().join(".vault.key"),
            redactor.clone(),
        );
        let cold_status = fresh.status(false);
        assert!(cold_status.configured && !cold_status.locked);
        assert_eq!(cold_status.masked_tail.as_deref(), Some("sk-or-••••4321"));
        assert_eq!(
            fresh.get_api_key().await.unwrap().unwrap().expose(),
            "sk-or-v1-autolocalkey4321"
        );

        let key2 = ApiKey::parse(Zeroizing::new("sk-or-v1-rotatedsecret5555".into())).unwrap();
        fresh
            .save_key(
                key2,
                VaultUnlockMode::Passphrase,
                Some(Zeroizing::new("new-strong-passphrase".into())),
                false,
            )
            .await
            .unwrap();
        assert!(!tmp.path().join(".vault.key").exists());
    }

    #[tokio::test]
    async fn tampered_ciphertext_fails_decryption_on_cold_read() {
        let (tmp, vault, redactor) = mk_vault();
        let key = ApiKey::parse(Zeroizing::new("sk-or-v1-tampertest0000".into())).unwrap();
        vault
            .save_key(key, VaultUnlockMode::AutoLocal, None, false)
            .await
            .unwrap();

        // Tamper ciphertext byte on disk
        let mut env: VaultEnvelope =
            serde_json::from_str(&fs::read_to_string(tmp.path().join("vault.enc")).unwrap())
                .unwrap();
        let mut ct = B64.decode(&env.ciphertext_b64).unwrap();
        ct[0] ^= 0xff;
        env.ciphertext_b64 = B64.encode(ct);
        fs::write(
            tmp.path().join("vault.enc"),
            serde_json::to_vec(&env).unwrap(),
        )
        .unwrap();

        let cold = EncryptedVaultStore::new(
            tmp.path().join("vault.enc"),
            tmp.path().join(".vault.key"),
            redactor,
        );
        assert!(cold.get_api_key().await.is_err());
    }
}
