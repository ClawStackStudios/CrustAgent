pub mod decisions;
pub mod models;
pub mod sse;

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use futures_util::StreamExt;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use reqwest::{redirect, Client};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use zeroize::Zeroizing;

use crate::error::{CoreError, CoreResult};
use crate::openrouter::models::{ModelInfo, OpenRouterModelsResponse};
use crate::openrouter::sse::{SseParser, StreamEvent};
use crate::security::keyring::SecretStore;
use crate::security::redactor::Redactor;

pub const OPENROUTER_BASE_URL: &str = "https://openrouter.ai/api/v1";
pub const APP_TITLE: &str = "CrustAgent";
pub const APP_REFERER: &str = "https://crustagent.app";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const IDLE_READ_TIMEOUT: Duration = Duration::from_secs(90);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub call_type: String,
    pub function: WireToolFunction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireToolFunction {
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireMessage {
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<WireToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_details: Option<Vec<Value>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReasoningConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<WireMessage>,
    pub stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<ReasoningConfig>,
}

#[async_trait]
pub trait LlmClient: Send + Sync {
    async fn fetch_models(&self) -> CoreResult<Vec<ModelInfo>>;

    async fn stream_chat(
        &self,
        request: ChatRequest,
        cancel: CancellationToken,
        tx: mpsc::Sender<StreamEvent>,
    ) -> CoreResult<()>;
}

pub struct OpenRouterClient {
    pub(crate) http: Client,
    pub(crate) base_url: String,
    secrets: Arc<dyn SecretStore>,
    pub(crate) redactor: Arc<Redactor>,
}

impl OpenRouterClient {
    pub fn new(secrets: Arc<dyn SecretStore>, redactor: Arc<Redactor>) -> CoreResult<Self> {
        let mut default_headers = HeaderMap::new();
        default_headers.insert(
            HeaderName::from_static("x-openrouter-title"),
            HeaderValue::from_static(APP_TITLE),
        );
        default_headers.insert(
            HeaderName::from_static("x-title"),
            HeaderValue::from_static(APP_TITLE),
        );
        default_headers.insert(
            HeaderName::from_static("http-referer"),
            HeaderValue::from_static(APP_REFERER),
        );

        let redirect_policy = redirect::Policy::custom(|attempt| {
            let url = attempt.url();
            if attempt.previous().len() >= 3 {
                attempt.error("too many redirects")
            } else if url.scheme() != "https" || url.host_str() != Some("openrouter.ai") {
                attempt.error("blocked redirect outside https://openrouter.ai")
            } else {
                attempt.follow()
            }
        });

        let http = Client::builder()
            .use_rustls_tls()
            .https_only(true)
            .min_tls_version(reqwest::tls::Version::TLS_1_2)
            .connect_timeout(CONNECT_TIMEOUT)
            .redirect(redirect_policy)
            .default_headers(default_headers)
            .build()
            .map_err(|e| CoreError::Internal(format!("failed to build HTTPS client: {e}")))?;

        Ok(Self {
            http,
            base_url: OPENROUTER_BASE_URL.to_string(),
            secrets,
            redactor,
        })
    }

    pub(crate) async fn auth_header(&self) -> CoreResult<HeaderValue> {
        let key = self
            .secrets
            .get_api_key()
            .await?
            .ok_or(CoreError::ApiKeyMissing)?;
        let bearer = Zeroizing::new(format!("Bearer {}", key.expose()));
        let mut val = HeaderValue::from_str(bearer.as_str())
            .map_err(|_| CoreError::Validation("invalid characters in API key header".into()))?;
        val.set_sensitive(true);
        Ok(val)
    }

    pub(crate) fn map_http_error(&self, status: u16, retry_after: Option<u64>, raw_body: &str) -> CoreError {
        let extracted = serde_json::from_str::<Value>(raw_body)
            .ok()
            .and_then(|v| {
                v.pointer("/error/message")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
            .unwrap_or_else(|| raw_body.chars().take(400).collect());
        let clean = self.redactor.redact(&extracted);
        match status {
            401 => CoreError::OpenRouterAuth(clean),
            402 => CoreError::OpenRouterCredits(clean),
            429 => CoreError::OpenRouterRateLimit {
                message: clean,
                retry_after_secs: retry_after,
            },
            _ => CoreError::OpenRouterUpstream(format!("HTTP {status}: {clean}")),
        }
    }
}

#[async_trait]
impl LlmClient for OpenRouterClient {
    async fn fetch_models(&self) -> CoreResult<Vec<ModelInfo>> {
        let url = format!("{}/models", self.base_url);
        let mut req = self.http.get(&url);
        if let Ok(auth) = self.auth_header().await {
            req = req.header(AUTHORIZATION, auth);
        }

        let resp = req
            .send()
            .await
            .map_err(|e| CoreError::OpenRouterUpstream(self.redactor.redact(&e.to_string())))?;

        let status = resp.status().as_u16();
        if !resp.status().is_success() {
            let retry = parse_retry_after(resp.headers());
            let body = resp.text().await.unwrap_or_default();
            return Err(self.map_http_error(status, retry, &body));
        }

        let parsed: OpenRouterModelsResponse = resp
            .json()
            .await
            .map_err(|e| CoreError::OpenRouterUpstream(self.redactor.redact(&e.to_string())))?;
        let mut models: Vec<ModelInfo> = parsed
            .data
            .into_iter()
            .map(|m| m.into_model_info())
            .collect();
        models.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(models)
    }

    async fn stream_chat(
        &self,
        request: ChatRequest,
        cancel: CancellationToken,
        tx: mpsc::Sender<StreamEvent>,
    ) -> CoreResult<()> {
        let auth = self.auth_header().await?;
        let url = format!("{}/chat/completions", self.base_url);

        let send_fut = self
            .http
            .post(&url)
            .header(AUTHORIZATION, auth)
            .header(CONTENT_TYPE, "application/json")
            .json(&request)
            .send();

        let resp = tokio::select! {
            biased;
            _ = cancel.cancelled() => return Err(CoreError::Cancelled),
            res = send_fut => res.map_err(|e| CoreError::OpenRouterUpstream(self.redactor.redact(&e.to_string())))?,
        };

        let status = resp.status().as_u16();
        if !resp.status().is_success() {
            let retry = parse_retry_after(resp.headers());
            let body = resp.text().await.unwrap_or_default();
            return Err(self.map_http_error(status, retry, &body));
        }

        let mut parser = SseParser::new();
        let mut stream = resp.bytes_stream();

        loop {
            let next_chunk = tokio::select! {
                biased;
                _ = cancel.cancelled() => return Err(CoreError::Cancelled),
                chunk = tokio::time::timeout(IDLE_READ_TIMEOUT, stream.next()) => {
                    match chunk {
                        Ok(item) => item,
                        Err(_) => return Err(CoreError::OpenRouterUpstream("stream idle timeout (90s)".into())),
                    }
                }
            };

            match next_chunk {
                Some(Ok(bytes)) => {
                    let events = parser.push_bytes(&bytes).map_err(|e| {
                        CoreError::OpenRouterUpstream(self.redactor.redact(&e.to_string()))
                    })?;
                    for ev in events {
                        let is_end = matches!(ev, StreamEvent::StreamEnd { .. });
                        if tx.send(ev).await.is_err() {
                            return Ok(());
                        }
                        if is_end {
                            return Ok(());
                        }
                    }
                }
                Some(Err(e)) => {
                    return Err(CoreError::OpenRouterUpstream(
                        self.redactor.redact(&e.to_string()),
                    ));
                }
                None => {
                    let tail = parser.finish().map_err(|e| {
                        CoreError::OpenRouterUpstream(self.redactor.redact(&e.to_string()))
                    })?;
                    for ev in tail {
                        let _ = tx.send(ev).await;
                    }
                    return Ok(());
                }
            }
        }
    }
}

pub(crate) fn parse_retry_after(headers: &HeaderMap) -> Option<u64> {
    headers
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok())
}
