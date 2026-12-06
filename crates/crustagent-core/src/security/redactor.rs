use std::io::{self, Write};
use std::sync::{Arc, OnceLock, RwLock};

use regex::Regex;
use tracing_subscriber::fmt::MakeWriter;
use zeroize::Zeroizing;

static GLOBAL_REDACTOR: OnceLock<Arc<Redactor>> = OnceLock::new();

pub struct Redactor {
    active_secrets: RwLock<Vec<Zeroizing<String>>>,
    re_or_v1: Regex,
    re_or_generic: Regex,
    re_bearer: Regex,
    re_env_key: Regex,
}

impl Redactor {
    pub fn new() -> Self {
        Self {
            active_secrets: RwLock::new(Vec::new()),
            re_or_v1: Regex::new(r"sk-or-v1-[A-Za-z0-9_-]{8,}").expect("valid regex"),
            re_or_generic: Regex::new(r"sk-or-[A-Za-z0-9_-]{8,}").expect("valid regex"),
            re_bearer: Regex::new(r#"(?i)(authorization\s*[:=]\s*bearer\s+)[^\s"',;]+"#)
                .expect("valid regex"),
            re_env_key: Regex::new(r#"(?i)(OPENROUTER_API_KEY\s*=\s*)[^\s"',;]+"#)
                .expect("valid regex"),
        }
    }

    pub fn global() -> Arc<Self> {
        GLOBAL_REDACTOR
            .get_or_init(|| Arc::new(Self::new()))
            .clone()
    }

    /// Register the active OpenRouter key (plus URL-encoded form) for exact scrubbing.
    /// Minimum length 8 prevents short test strings from corrupting normal output.
    pub fn set_active_secret(&self, secret: Option<&str>) {
        let mut guard = self
            .active_secrets
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.clear();
        if let Some(raw) = secret {
            if raw.len() >= 8 {
                guard.push(Zeroizing::new(raw.to_string()));
                let encoded = percent_encode_key(raw);
                if encoded != raw {
                    guard.push(Zeroizing::new(encoded));
                }
            }
        }
    }

    /// Scrub exact active secrets and known OpenRouter / Bearer patterns.
    /// Uses `try_read()` so panic hooks never deadlock if a panic occurs mid-rotation.
    pub fn redact(&self, input: &str) -> String {
        let mut out = input.to_string();

        if let Ok(guard) = self.active_secrets.try_read() {
            for secret in guard.iter() {
                if secret.len() >= 8 && out.contains(secret.as_str()) {
                    out = out.replace(secret.as_str(), "[REDACTED]");
                }
            }
        }

        out = self.re_or_v1.replace_all(&out, "[REDACTED]").into_owned();
        out = self
            .re_or_generic
            .replace_all(&out, "[REDACTED]")
            .into_owned();
        out = self
            .re_bearer
            .replace_all(&out, "${1}[REDACTED]")
            .into_owned();
        out = self
            .re_env_key
            .replace_all(&out, "${1}[REDACTED]")
            .into_owned();
        out
    }

    /// Install a redacted panic hook and redacted tracing subscriber once at app boot.
    pub fn install_boot_hooks(redactor: Arc<Self>) {
        let _ = GLOBAL_REDACTOR.set(redactor.clone());

        let hook_redactor = redactor.clone();
        std::panic::set_hook(Box::new(move |info| {
            let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
                (*s).to_string()
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.clone()
            } else {
                "non-string panic payload".to_string()
            };
            let loc = info
                .location()
                .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
                .unwrap_or_else(|| "unknown".to_string());
            let clean = hook_redactor.redact(&payload);
            let _ = writeln!(io::stderr(), "CrustAgent panic at {loc}: {clean}");
        }));

        let writer = RedactingStderrMakeWriter { redactor };
        let _ = tracing_subscriber::fmt()
            .with_writer(writer)
            .with_ansi(false)
            .try_init();
    }
}

impl Default for Redactor {
    fn default() -> Self {
        Self::new()
    }
}

fn percent_encode_key(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[derive(Clone)]
struct RedactingStderrMakeWriter {
    redactor: Arc<Redactor>,
}

struct RedactingWriter {
    redactor: Arc<Redactor>,
    buf: Vec<u8>,
}

impl<'a> MakeWriter<'a> for RedactingStderrMakeWriter {
    type Writer = RedactingWriter;

    fn make_writer(&'a self) -> Self::Writer {
        RedactingWriter {
            redactor: self.redactor.clone(),
            buf: Vec::new(),
        }
    }
}

impl Write for RedactingWriter {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.buf.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.buf.is_empty() {
            return Ok(());
        }
        let text = String::from_utf8_lossy(&self.buf);
        let scrubbed = self.redactor.redact(&text);
        self.buf.clear();
        io::stderr().write_all(scrubbed.as_bytes())
    }
}

impl Drop for RedactingWriter {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_exact_and_regex_openrouter_keys() {
        let r = Redactor::new();
        r.set_active_secret(Some("sk-or-v1-supersecretkey987654321"));

        let sample = "Authorization: Bearer sk-or-v1-supersecretkey987654321 failed; \
                      OPENROUTER_API_KEY=other_secret_val; partial=sk-or-v1-12345678";
        let clean = r.redact(sample);
        assert!(!clean.contains("supersecretkey"));
        assert!(!clean.contains("other_secret_val"));
        assert!(!clean.contains("sk-or-v1-12345678"));
        assert!(clean.contains("Authorization: Bearer [REDACTED]"));
        assert!(clean.contains("OPENROUTER_API_KEY=[REDACTED]"));
    }

    #[test]
    fn redacts_without_deadlock_when_write_lock_held() {
        let r = Redactor::new();
        let _write_guard = r.active_secrets.write().unwrap();
        let clean = r.redact("leaked sk-or-v1-abcdef1234567890 here");
        assert_eq!(clean, "leaked [REDACTED] here");
    }

    #[test]
    fn ignores_short_active_secret_noise() {
        let r = Redactor::new();
        r.set_active_secret(Some("abc"));
        assert_eq!(r.redact("abcdef"), "abcdef");
    }
}
