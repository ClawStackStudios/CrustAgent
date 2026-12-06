use serde::Serialize;
use thiserror::Error;

use crate::security::redactor::Redactor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    ValidationError,
    NotFound,
    KeyringUnavailable,
    VaultLocked,
    ApiKeyMissing,
    OpenrouterAuth,
    OpenrouterCredits,
    OpenrouterRateLimit,
    OpenrouterUpstream,
    TurnAlreadyActive,
    GateNotFound,
    BoundaryViolation,
    Conflict,
    DatabaseError,
    Cancelled,
    InternalError,
}

#[derive(Debug, Clone, Serialize)]
pub struct RedactedError {
    pub code: ErrorCode,
    pub message: String,
    pub retryable: bool,
    pub retry_after_secs: Option<u64>,
}

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("validation error: {0}")]
    Validation(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("OS keyring unavailable: {0}")]
    KeyringUnavailable(String),

    #[error("encrypted vault is locked — enter your vault passphrase to unlock")]
    VaultLocked,

    #[error("OpenRouter API key is not configured")]
    ApiKeyMissing,

    #[error("OpenRouter authentication failed: {0}")]
    OpenRouterAuth(String),

    #[error("OpenRouter insufficient credits: {0}")]
    OpenRouterCredits(String),

    #[error("OpenRouter rate limited: {message}")]
    OpenRouterRateLimit {
        message: String,
        retry_after_secs: Option<u64>,
    },

    #[error("OpenRouter upstream error: {0}")]
    OpenRouterUpstream(String),

    #[error("a turn is already active for conversation {0}")]
    TurnAlreadyActive(String),

    #[error("gate request not found or expired: {0}")]
    GateNotFound(String),

    #[error("boundary violation: {0}")]
    BoundaryViolation(String),

    #[error("conflict: {0}")]
    Conflict(String),

    #[error("database error: {0}")]
    Database(String),

    #[error("io error: {0}")]
    Io(String),

    #[error("operation cancelled")]
    Cancelled,

    #[error("internal error: {0}")]
    Internal(String),
}

impl CoreError {
    pub fn into_redacted(&self, redactor: &Redactor) -> RedactedError {
        let (code, retryable, retry_after_secs) = match self {
            Self::Validation(_) => (ErrorCode::ValidationError, false, None),
            Self::NotFound(_) => (ErrorCode::NotFound, false, None),
            Self::KeyringUnavailable(_) => (ErrorCode::KeyringUnavailable, false, None),
            Self::VaultLocked => (ErrorCode::VaultLocked, false, None),
            Self::ApiKeyMissing => (ErrorCode::ApiKeyMissing, false, None),
            Self::OpenRouterAuth(_) => (ErrorCode::OpenrouterAuth, false, None),
            Self::OpenRouterCredits(_) => (ErrorCode::OpenrouterCredits, false, None),
            Self::OpenRouterRateLimit {
                retry_after_secs, ..
            } => (ErrorCode::OpenrouterRateLimit, true, *retry_after_secs),
            Self::OpenRouterUpstream(_) => (ErrorCode::OpenrouterUpstream, true, None),
            Self::TurnAlreadyActive(_) => (ErrorCode::TurnAlreadyActive, false, None),
            Self::GateNotFound(_) => (ErrorCode::GateNotFound, false, None),
            Self::BoundaryViolation(_) => (ErrorCode::BoundaryViolation, false, None),
            Self::Conflict(_) => (ErrorCode::Conflict, false, None),
            Self::Database(_) => (ErrorCode::DatabaseError, false, None),
            Self::Io(_) => (ErrorCode::InternalError, false, None),
            Self::Cancelled => (ErrorCode::Cancelled, false, None),
            Self::Internal(_) => (ErrorCode::InternalError, false, None),
        };
        RedactedError {
            code,
            message: redactor.redact(&self.to_string()),
            retryable,
            retry_after_secs,
        }
    }
}

impl From<rusqlite::Error> for CoreError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Database(e.to_string())
    }
}

impl From<std::io::Error> for CoreError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e.to_string())
    }
}

impl From<serde_json::Error> for CoreError {
    fn from(e: serde_json::Error) -> Self {
        Self::Validation(e.to_string())
    }
}

pub type CoreResult<T> = Result<T, CoreError>;
