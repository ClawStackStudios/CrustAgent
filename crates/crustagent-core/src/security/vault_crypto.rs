use std::fs;
use std::io::Write;
use std::path::Path;

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::brain::{ensure_real_dir, write_file_0600};
use crate::error::{CoreError, CoreResult};
use crate::security::keyring::{KeyringBackendKind, VaultUnlockMode};

pub const VAULT_VERSION: u32 = 1;
pub const ARGON2_M_COST_KIB: u32 = 65_536; // 64 MiB (OWASP baseline)
pub const ARGON2_T_COST: u32 = 3;
pub const ARGON2_P_COST: u32 = 1;
pub const MIN_PASSPHRASE_LEN: usize = 8;
pub const MAX_PASSPHRASE_LEN: usize = 256;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Argon2ParamsMeta {
    pub algorithm: String,
    pub m_cost_kib: u32,
    pub t_cost: u32,
    pub p_cost: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultEnvelope {
    pub version: u32,
    pub mode: VaultUnlockMode,
    pub kdf: Option<Argon2ParamsMeta>,
    pub salt_b64: String,
    pub nonce_b64: String,
    pub ciphertext_b64: String,
}

pub fn aad_for_mode(mode: VaultUnlockMode) -> &'static [u8] {
    match mode {
        VaultUnlockMode::Passphrase => b"crustagent:vault:v1:passphrase",
        VaultUnlockMode::AutoLocal => b"crustagent:vault:v1:auto_local",
    }
}

pub fn backend_for_mode(mode: VaultUnlockMode) -> KeyringBackendKind {
    match mode {
        VaultUnlockMode::Passphrase => KeyringBackendKind::EncryptedVaultPassphrase,
        VaultUnlockMode::AutoLocal => KeyringBackendKind::EncryptedVaultAuto,
    }
}

pub fn random_bytes<const N: usize>() -> CoreResult<[u8; N]> {
    let mut buf = [0u8; N];
    getrandom::getrandom(&mut buf)
        .map_err(|e| CoreError::Internal(format!("OS CSPRNG unavailable: {e}")))?;
    Ok(buf)
}

pub fn reject_symlink(path: &Path) -> CoreResult<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => Err(CoreError::BoundaryViolation(format!(
            "refusing to access symlinked vault file '{}'",
            path.display()
        ))),
        Ok(_) | Err(_) => Ok(()),
    }
}

pub fn atomic_write_0600(target: &Path, bytes: &[u8]) -> CoreResult<()> {
    let parent = target.parent().ok_or_else(|| {
        CoreError::Io(format!("vault path '{}' has no parent directory", target.display()))
    })?;
    ensure_real_dir(parent)?;
    reject_symlink(target)?;
    let tmp = parent.join(format!(".tmp.vault.{}", Uuid::new_v4()));
    write_file_0600(&tmp, bytes)?;
    fs::rename(&tmp, target)?;
    Ok(())
}

pub fn wipe_and_remove(path: &Path) -> CoreResult<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => {
            fs::remove_file(path)?;
            return Ok(());
        }
        Ok(meta) if meta.is_file() => {
            if let Ok(mut f) = fs::OpenOptions::new().write(true).open(path) {
                let zeros = vec![0u8; meta.len().min(65_536) as usize];
                let _ = f.write_all(&zeros);
                let _ = f.sync_all();
            }
            fs::remove_file(path)?;
        }
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(CoreError::from(e)),
    }
    Ok(())
}

pub fn derive_passphrase_key(
    passphrase: &[u8],
    salt: &[u8],
    m_cost: u32,
    t_cost: u32,
    p_cost: u32,
) -> CoreResult<Zeroizing<[u8; 32]>> {
    let params = Params::new(m_cost, t_cost, p_cost, Some(32))
        .map_err(|e| CoreError::Internal(format!("invalid Argon2id params: {e}")))?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut out = Zeroizing::new([0u8; 32]);
    argon2
        .hash_password_into(passphrase, salt, &mut *out)
        .map_err(|e| CoreError::Internal(format!("Argon2id derivation failed: {e}")))?;
    Ok(out)
}

pub fn derive_local_key(master: &[u8], salt: &[u8]) -> Zeroizing<[u8; 32]> {
    let mut hasher = Sha256::new();
    hasher.update(b"crustagent:vault:v1:auto_local:kdf");
    hasher.update(master);
    hasher.update(salt);
    let digest = hasher.finalize();
    let mut out = Zeroizing::new([0u8; 32]);
    out.copy_from_slice(&digest);
    out
}

pub fn encrypt_with_key(
    key: &[u8; 32],
    nonce_bytes: &[u8; 12],
    plaintext: &[u8],
    mode: VaultUnlockMode,
) -> CoreResult<Vec<u8>> {
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|e| CoreError::Internal(format!("AES-256-GCM init error: {e}")))?;
    let nonce = Nonce::from_slice(nonce_bytes);
    cipher
        .encrypt(
            nonce,
            Payload {
                msg: plaintext,
                aad: aad_for_mode(mode),
            },
        )
        .map_err(|e| CoreError::Internal(format!("AES-256-GCM encryption failed: {e}")))
}

pub fn decrypt_with_key(
    key: &[u8; 32],
    nonce_bytes: &[u8],
    ciphertext: &[u8],
    mode: VaultUnlockMode,
) -> CoreResult<Zeroizing<Vec<u8>>> {
    if nonce_bytes.len() != 12 {
        return Err(CoreError::Validation("corrupt vault nonce length".into()));
    }
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|e| CoreError::Internal(format!("AES-256-GCM init error: {e}")))?;
    let nonce = Nonce::from_slice(nonce_bytes);
    let pt = cipher
        .decrypt(
            nonce,
            Payload {
                msg: ciphertext,
                aad: aad_for_mode(mode),
            },
        )
        .map_err(|_| match mode {
            VaultUnlockMode::Passphrase => {
                CoreError::Validation("Invalid vault passphrase or corrupted vault file.".into())
            }
            VaultUnlockMode::AutoLocal => CoreError::Validation(
                "Encrypted local vault could not be decrypted with ~/.crustagent/.vault.key. Remove and re-enter your API key."
                    .into(),
            ),
        })?;
    Ok(Zeroizing::new(pt))
}
