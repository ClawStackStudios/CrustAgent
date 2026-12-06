use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::OnceCell;
use zeroize::Zeroizing;

use crate::brain::BrainPaths;
use crate::error::{CoreError, CoreResult};
use crate::security::keyring::{
    ApiKey, ApiKeyStatus, KeyringBackendKind, OsKeyringStore, SecretStore, VaultUnlockMode,
};
use crate::security::redactor::Redactor;
use crate::security::vault::EncryptedVaultStore;

/// Composite secret store: uses the native OS Keyring when available, and seamlessly
/// falls back to `EncryptedVaultStore` (`~/.crustagent/vault.enc`) in webtop, container,
/// headless, or proot environments without D-Bus Secret Service.
pub struct HybridSecretStore {
    os: OsKeyringStore,
    vault: EncryptedVaultStore,
    os_probe: OnceCell<Result<(), String>>,
}

impl HybridSecretStore {
    pub fn new(paths: &BrainPaths, redactor: Arc<Redactor>) -> Self {
        Self {
            os: OsKeyringStore::new(redactor.clone()),
            vault: EncryptedVaultStore::from_brain_paths(paths, redactor),
            os_probe: OnceCell::new(),
        }
    }

    async fn os_probe_result(&self) -> &Result<(), String> {
        self.os_probe.get_or_init(|| self.os.probe()).await
    }
}

#[async_trait]
impl SecretStore for HybridSecretStore {
    async fn set_api_key(&self, key: ApiKey) -> CoreResult<ApiKeyStatus> {
        if self.os_probe_result().await.is_ok() {
            let status = self.os.set_api_key(key).await?;
            self.vault.clear_files_and_cache();
            return Ok(status);
        }
        Err(CoreError::Validation(
            "OS keyring is unavailable; select Passphrase-Locked or Auto-Unlocked encrypted vault mode."
                .into(),
        ))
    }

    async fn set_api_key_vault(
        &self,
        key: ApiKey,
        mode: VaultUnlockMode,
        passphrase: Option<Zeroizing<String>>,
    ) -> CoreResult<ApiKeyStatus> {
        let os_avail = self.os_probe_result().await.is_ok();
        self.vault.save_key(key, mode, passphrase, os_avail).await
    }

    async fn unlock_vault(&self, passphrase: Zeroizing<String>) -> CoreResult<ApiKeyStatus> {
        let os_avail = self.os_probe_result().await.is_ok();
        self.vault.unlock(passphrase, os_avail).await
    }

    async fn lock_vault(&self) -> CoreResult<ApiKeyStatus> {
        let os_avail = self.os_probe_result().await.is_ok();
        Ok(self.vault.lock(os_avail))
    }

    async fn get_api_key(&self) -> CoreResult<Option<ApiKey>> {
        if self.os_probe_result().await.is_ok() {
            if let Ok(Some(k)) = self.os.get_api_key().await {
                return Ok(Some(k));
            }
            if self.vault.vault_exists() {
                return self.vault.get_api_key().await;
            }
            return Ok(None);
        }
        self.vault.get_api_key().await
    }

    async fn delete_api_key(&self) -> CoreResult<ApiKeyStatus> {
        let os_avail = self.os_probe_result().await.is_ok();
        self.vault.delete()?;
        if os_avail {
            let _ = self.os.delete_api_key().await;
        }
        Ok(self.status().await)
    }

    async fn status(&self) -> ApiKeyStatus {
        match self.os_probe_result().await {
            Ok(()) => {
                if let Ok(Some(k)) = self.os.get_api_key().await {
                    return ApiKeyStatus {
                        configured: true,
                        locked: false,
                        masked_tail: Some(k.masked_tail()),
                        backend: KeyringBackendKind::OsKeyring,
                        os_keyring_available: true,
                        diagnostic: None,
                    };
                }
                if self.vault.vault_exists() {
                    return self.vault.status(true);
                }
                ApiKeyStatus {
                    configured: false,
                    locked: false,
                    masked_tail: None,
                    backend: KeyringBackendKind::OsKeyring,
                    os_keyring_available: true,
                    diagnostic: None,
                }
            }
            Err(diag) => {
                if self.vault.vault_exists() {
                    return self.vault.status(false);
                }
                ApiKeyStatus {
                    configured: false,
                    locked: false,
                    masked_tail: None,
                    backend: KeyringBackendKind::Unavailable,
                    os_keyring_available: false,
                    diagnostic: Some(format!(
                        "{diag} Use CrustAgent's encrypted local vault (~/.crustagent/vault.enc) below."
                    )),
                }
            }
        }
    }
}
