use std::fmt;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::error::{CoreError, CoreResult};
use crate::security::redactor::Redactor;

pub const KEYRING_SERVICE: &str = "com.crustagent.desktop";
pub const KEYRING_ACCOUNT: &str = "openrouter_api_key";
const KEYRING_TIMEOUT: Duration = Duration::from_secs(10);

/// Wrapper around the OpenRouter API key. Zeroized on drop, NEVER implements Serialize,
/// and always renders `[REDACTED]` in Debug/Display.
#[derive(Clone)]
pub struct ApiKey(Zeroizing<String>);

impl ApiKey {
    pub fn parse(raw: Zeroizing<String>) -> CoreResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(CoreError::Validation("API key cannot be empty".into()));
        }
        if trimmed.len() > 512 {
            return Err(CoreError::Validation("API key exceeds max length".into()));
        }
        if trimmed.bytes().any(|b| b < 0x21 || b == 0x7f) {
            return Err(CoreError::Validation(
                "API key contains invalid control or whitespace characters".into(),
            ));
        }
        let mut owned = Zeroizing::new(String::with_capacity(trimmed.len()));
        owned.push_str(trimmed);
        Ok(Self(owned))
    }

    pub fn expose(&self) -> &str {
        self.0.as_str()
    }

    /// Reveal only the last 4 chars when key length >= 12 so short/test inputs never echo.
    pub fn masked_tail(&self) -> String {
        let s = self.0.as_str();
        if s.len() < 12 {
            return "••••••••".to_string();
        }
        let tail: String = s
            .chars()
            .rev()
            .take(4)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        if s.starts_with("sk-or-") {
            format!("sk-or-••••{tail}")
        } else {
            format!("••••{tail}")
        }
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

impl fmt::Display for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

#[derive(Deserialize)]
pub struct SetApiKeyInput {
    pub key: Zeroizing<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultUnlockMode {
    Passphrase,
    AutoLocal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyringBackendKind {
    OsKeyring,
    EncryptedVaultPassphrase,
    EncryptedVaultAuto,
    InMemory,
    Unavailable,
}

#[derive(Debug, Clone, Serialize)]
pub struct ApiKeyStatus {
    pub configured: bool,
    pub locked: bool,
    pub masked_tail: Option<String>,
    pub backend: KeyringBackendKind,
    pub os_keyring_available: bool,
    pub diagnostic: Option<String>,
}

#[async_trait]
pub trait SecretStore: Send + Sync {
    async fn set_api_key(&self, key: ApiKey) -> CoreResult<ApiKeyStatus>;
    async fn set_api_key_vault(
        &self,
        key: ApiKey,
        mode: VaultUnlockMode,
        passphrase: Option<Zeroizing<String>>,
    ) -> CoreResult<ApiKeyStatus> {
        let _ = (mode, passphrase);
        self.set_api_key(key).await
    }
    async fn unlock_vault(&self, passphrase: Zeroizing<String>) -> CoreResult<ApiKeyStatus> {
        let _ = passphrase;
        Ok(self.status().await)
    }
    async fn lock_vault(&self) -> CoreResult<ApiKeyStatus> {
        Ok(self.status().await)
    }
    async fn get_api_key(&self) -> CoreResult<Option<ApiKey>>;
    async fn delete_api_key(&self) -> CoreResult<ApiKeyStatus>;
    async fn status(&self) -> ApiKeyStatus;
}

/// Primary OWASP OS-native credential vault (Linux pure-Rust D-Bus Secret Service,
/// macOS Keychain, Windows Credential Manager). All calls run in `spawn_blocking`
/// with a timeout so a locked D-Bus keyring never deadlocks Tokio.
pub struct OsKeyringStore {
    redactor: Arc<Redactor>,
    cache: RwLock<Option<ApiKey>>,
}

const KEYRING_PROBE_TIMEOUT: Duration = Duration::from_secs(3);

impl OsKeyringStore {
    pub fn new(redactor: Arc<Redactor>) -> Self {
        Self {
            redactor,
            cache: RwLock::new(None),
        }
    }

    /// Probe whether the OS credential vault is reachable (3s timeout).
    /// Respects `CRUSTAGENT_FORCE_VAULT=1` so webtop/proot fallback can be tested or forced.
    pub async fn probe(&self) -> Result<(), String> {
        if matches!(
            std::env::var("CRUSTAGENT_FORCE_VAULT").as_deref(),
            Ok("1" | "true" | "TRUE")
        ) {
            return Err("Encrypted local vault forced via CRUSTAGENT_FORCE_VAULT".into());
        }

        let join = tokio::task::spawn_blocking(|| {
            let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT)?;
            match entry.get_password() {
                Ok(pw) => Ok(Some(Zeroizing::new(pw))),
                Err(keyring::Error::NoEntry) => Ok(None),
                Err(e) => Err(e),
            }
        });

        let res = match tokio::time::timeout(KEYRING_PROBE_TIMEOUT, join).await {
            Ok(Ok(inner)) => inner.map_err(map_keyring_err),
            Ok(Err(e)) => Err(CoreError::KeyringUnavailable(format!(
                "keyring probe task join error: {e}"
            ))),
            Err(_) => Err(CoreError::KeyringUnavailable(
                "OS keyring probe timed out (no unlocked Secret Service / Keychain detected)"
                    .into(),
            )),
        };

        match res {
            Ok(Some(raw)) => {
                if let Ok(parsed) = ApiKey::parse(raw) {
                    self.redactor.set_active_secret(Some(parsed.expose()));
                    if let Ok(mut guard) = self.cache.write() {
                        *guard = Some(parsed);
                    }
                }
                Ok(())
            }
            Ok(None) => Ok(()),
            Err(e) => Err(self.redactor.redact(&e.to_string())),
        }
    }

    async fn run_blocking<F, T>(op: F) -> CoreResult<T>
    where
        F: FnOnce() -> Result<T, keyring::Error> + Send + 'static,
        T: Send + 'static,
    {
        let join = tokio::task::spawn_blocking(op);
        let res = tokio::time::timeout(KEYRING_TIMEOUT, join)
            .await
            .map_err(|_| {
                CoreError::KeyringUnavailable(
                    "OS keyring timed out after 10s (ensure your desktop Secret Service / Keychain is unlocked)"
                        .into(),
                )
            })?
            .map_err(|e| CoreError::KeyringUnavailable(format!("keyring task join error: {e}")))?;

        res.map_err(map_keyring_err)
    }
}

fn map_keyring_err(err: keyring::Error) -> CoreError {
    match err {
        keyring::Error::NoStorageAccess(e) | keyring::Error::PlatformFailure(e) => {
            CoreError::KeyringUnavailable(format!("OS Secret Service unavailable ({e})."))
        }
        keyring::Error::TooLong(_, max) => {
            CoreError::Validation(format!("API key exceeds OS keyring limit ({max} bytes)"))
        }
        other => CoreError::KeyringUnavailable(format!("OS keyring error: {other}")),
    }
}

#[async_trait]
impl SecretStore for OsKeyringStore {
    async fn set_api_key(&self, key: ApiKey) -> CoreResult<ApiKeyStatus> {
        let masked = key.masked_tail();
        let secret_copy = Zeroizing::new(key.expose().to_string());
        Self::run_blocking(move || {
            let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT)?;
            entry.set_password(secret_copy.as_str())
        })
        .await?;

        self.redactor.set_active_secret(Some(key.expose()));
        if let Ok(mut guard) = self.cache.write() {
            *guard = Some(key);
        }

        Ok(ApiKeyStatus {
            configured: true,
            locked: false,
            masked_tail: Some(masked),
            backend: KeyringBackendKind::OsKeyring,
            os_keyring_available: true,
            diagnostic: None,
        })
    }

    async fn get_api_key(&self) -> CoreResult<Option<ApiKey>> {
        if let Ok(guard) = self.cache.read() {
            if let Some(cached) = guard.as_ref() {
                return Ok(Some(cached.clone()));
            }
        }

        let fetched = Self::run_blocking(|| {
            let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT)?;
            match entry.get_password() {
                Ok(pw) => Ok(Some(Zeroizing::new(pw))),
                Err(keyring::Error::NoEntry) => Ok(None),
                Err(e) => Err(e),
            }
        })
        .await?;

        match fetched {
            Some(raw) => {
                let parsed = ApiKey::parse(raw)?;
                self.redactor.set_active_secret(Some(parsed.expose()));
                if let Ok(mut guard) = self.cache.write() {
                    *guard = Some(parsed.clone());
                }
                Ok(Some(parsed))
            }
            None => Ok(None),
        }
    }

    async fn delete_api_key(&self) -> CoreResult<ApiKeyStatus> {
        Self::run_blocking(|| {
            let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT)?;
            match entry.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
                Err(e) => Err(e),
            }
        })
        .await?;

        self.redactor.set_active_secret(None);
        if let Ok(mut guard) = self.cache.write() {
            *guard = None;
        }

        Ok(ApiKeyStatus {
            configured: false,
            locked: false,
            masked_tail: None,
            backend: KeyringBackendKind::OsKeyring,
            os_keyring_available: true,
            diagnostic: None,
        })
    }

    async fn status(&self) -> ApiKeyStatus {
        match self.get_api_key().await {
            Ok(Some(key)) => ApiKeyStatus {
                configured: true,
                locked: false,
                masked_tail: Some(key.masked_tail()),
                backend: KeyringBackendKind::OsKeyring,
                os_keyring_available: true,
                diagnostic: None,
            },
            Ok(None) => ApiKeyStatus {
                configured: false,
                locked: false,
                masked_tail: None,
                backend: KeyringBackendKind::OsKeyring,
                os_keyring_available: true,
                diagnostic: None,
            },
            Err(e) => ApiKeyStatus {
                configured: false,
                locked: false,
                masked_tail: None,
                backend: KeyringBackendKind::Unavailable,
                os_keyring_available: false,
                diagnostic: Some(self.redactor.redact(&e.to_string())),
            },
        }
    }
}

/// Deterministic in-memory store strictly for unit and integration tests.
pub struct InMemorySecretStore {
    redactor: Arc<Redactor>,
    slot: RwLock<Option<ApiKey>>,
}

impl InMemorySecretStore {
    pub fn new(redactor: Arc<Redactor>) -> Self {
        Self {
            redactor,
            slot: RwLock::new(None),
        }
    }
}

#[async_trait]
impl SecretStore for InMemorySecretStore {
    async fn set_api_key(&self, key: ApiKey) -> CoreResult<ApiKeyStatus> {
        let masked = key.masked_tail();
        self.redactor.set_active_secret(Some(key.expose()));
        *self.slot.write().unwrap() = Some(key);
        Ok(ApiKeyStatus {
            configured: true,
            locked: false,
            masked_tail: Some(masked),
            backend: KeyringBackendKind::InMemory,
            os_keyring_available: true,
            diagnostic: None,
        })
    }

    async fn get_api_key(&self) -> CoreResult<Option<ApiKey>> {
        Ok(self.slot.read().unwrap().clone())
    }

    async fn delete_api_key(&self) -> CoreResult<ApiKeyStatus> {
        self.redactor.set_active_secret(None);
        *self.slot.write().unwrap() = None;
        Ok(ApiKeyStatus {
            configured: false,
            locked: false,
            masked_tail: None,
            backend: KeyringBackendKind::InMemory,
            os_keyring_available: true,
            diagnostic: None,
        })
    }

    async fn status(&self) -> ApiKeyStatus {
        let guard = self.slot.read().unwrap();
        match guard.as_ref() {
            Some(k) => ApiKeyStatus {
                configured: true,
                locked: false,
                masked_tail: Some(k.masked_tail()),
                backend: KeyringBackendKind::InMemory,
                os_keyring_available: true,
                diagnostic: None,
            },
            None => ApiKeyStatus {
                configured: false,
                locked: false,
                masked_tail: None,
                backend: KeyringBackendKind::InMemory,
                os_keyring_available: true,
                diagnostic: None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_key_debug_display_and_masking_never_leak() {
        let k = ApiKey::parse(Zeroizing::new("sk-or-v1-abcdefgh1234".into())).unwrap();
        assert_eq!(format!("{k:?}"), "[REDACTED]");
        assert_eq!(format!("{k}"), "[REDACTED]");
        assert_eq!(k.masked_tail(), "sk-or-••••1234");

        let short = ApiKey::parse(Zeroizing::new("shortkey".into())).unwrap();
        assert_eq!(short.masked_tail(), "••••••••");
    }

    #[test]
    fn api_key_rejects_control_chars_and_empty() {
        assert!(ApiKey::parse(Zeroizing::new("   ".into())).is_err());
        assert!(ApiKey::parse(Zeroizing::new("sk-or-v1-abc\r\nEvil: 1".into())).is_err());
    }

    #[tokio::test]
    async fn in_memory_store_syncs_redactor() {
        let redactor = Arc::new(Redactor::new());
        let store = InMemorySecretStore::new(redactor.clone());
        let key = ApiKey::parse(Zeroizing::new("sk-or-v1-secretvalue9999".into())).unwrap();

        let st = store.set_api_key(key).await.unwrap();
        assert!(st.configured);
        assert_eq!(st.masked_tail.as_deref(), Some("sk-or-••••9999"));
        assert_eq!(
            redactor.redact("oops sk-or-v1-secretvalue9999"),
            "oops [REDACTED]"
        );

        store.delete_api_key().await.unwrap();
        assert!(!store.status().await.configured);
    }
}
