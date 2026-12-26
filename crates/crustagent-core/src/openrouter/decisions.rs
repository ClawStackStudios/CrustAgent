use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::error::{CoreError, CoreResult};
use crate::openrouter::models::{ModelInfo, OpenRouterModelsResponse};
use crate::openrouter::{parse_retry_after, OpenRouterClient};

pub const DECISIONS_TIMEOUT: Duration = Duration::from_secs(12);
pub const DECISION_MODELS_QUERY: &str = "output_modalities=decisions";

#[derive(Debug, Clone, Serialize)]
pub struct DecisionRequest {
    pub model: String,
    pub state: Value,
    pub questions: HashMap<String, DecisionQuestion>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DecisionQuestion {
    Noul {
        instructions: String,
    },
    Choice {
        instructions: String,
        criteria: HashMap<String, String>,
    },
    Score {
        instructions: String,
        criteria: Vec<String>,
    },
}

#[derive(Debug, Clone, Deserialize)]
pub struct DecisionResponse {
    #[serde(default)]
    pub answers: HashMap<String, DecisionAnswer>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub usage: Option<DecisionUsage>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DecisionAnswer {
    Noul {
        #[serde(alias = "noul")]
        probability: f64,
    },
    Choice {
        choice: String,
        #[serde(default)]
        probabilities: HashMap<String, f64>,
    },
    Score {
        score: f64,
        #[serde(default)]
        probabilities: Option<HashMap<String, f64>>,
    },
    Refusal,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct DecisionUsage {
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    pub cost: Option<f64>,
}

impl DecisionAnswer {
    pub fn as_noul(&self) -> Option<f64> {
        match self {
            Self::Noul { probability } => Some(*probability),
            _ => None,
        }
    }

    pub fn as_choice(&self) -> Option<(&str, &HashMap<String, f64>)> {
        match self {
            Self::Choice { choice, probabilities } => Some((choice.as_str(), probabilities)),
            _ => None,
        }
    }

    pub fn as_score(&self) -> Option<f64> {
        match self {
            Self::Score { score, .. } => Some(*score),
            _ => None,
        }
    }

    /// Margin between the top two probabilities (`top1 - top2`).
    /// Returns `None` if fewer than 2 options have finite probabilities.
    pub fn choice_margin(&self) -> Option<f64> {
        let Self::Choice { probabilities, .. } = self else {
            return None;
        };
        let mut vals: Vec<f64> = probabilities.values().copied().filter(|v| v.is_finite()).collect();
        if vals.len() < 2 {
            return None;
        }
        vals.sort_by(|a, b| b.total_cmp(a));
        Some((vals[0] - vals[1]).max(0.0))
    }
}

#[async_trait]
pub trait DecisionsClient: Send + Sync {
    async fn fetch_decision_models(&self) -> CoreResult<Vec<ModelInfo>>;

    async fn evaluate_decisions(
        &self,
        request: DecisionRequest,
        cancel: CancellationToken,
    ) -> CoreResult<DecisionResponse>;
}

#[async_trait]
impl DecisionsClient for OpenRouterClient {
    async fn fetch_decision_models(&self) -> CoreResult<Vec<ModelInfo>> {
        let url = format!("{}/models?{}", self.base_url, DECISION_MODELS_QUERY);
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

    async fn evaluate_decisions(
        &self,
        request: DecisionRequest,
        cancel: CancellationToken,
    ) -> CoreResult<DecisionResponse> {
        let auth = self.auth_header().await?;
        let url = format!("{}/decisions", self.base_url);

        let send_fut = tokio::time::timeout(
            DECISIONS_TIMEOUT,
            self.http
                .post(&url)
                .header(AUTHORIZATION, auth)
                .header(CONTENT_TYPE, "application/json")
                .json(&request)
                .send(),
        );

        let resp = tokio::select! {
            biased;
            _ = cancel.cancelled() => return Err(CoreError::Cancelled),
            res = send_fut => match res {
                Ok(Ok(r)) => r,
                Ok(Err(e)) => return Err(CoreError::OpenRouterUpstream(self.redactor.redact(&e.to_string()))),
                Err(_) => return Err(CoreError::OpenRouterUpstream("decisions request timed out (12s)".into())),
            },
        };

        let status = resp.status().as_u16();
        let retry = parse_retry_after(resp.headers());
        let body = resp
            .text()
            .await
            .map_err(|e| CoreError::OpenRouterUpstream(self.redactor.redact(&e.to_string())))?;
        if status >= 400 {
            return Err(self.map_http_error(status, retry, &body));
        }

        serde_json::from_str::<DecisionResponse>(&body).map_err(|e| {
            let snippet: String = self.redactor.redact(&body).chars().take(300).collect();
            CoreError::OpenRouterUpstream(format!("decisions decode error: {e} | body={snippet}"))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_openrouter_decisions_response_all_variants() {
        let raw = r#"{
            "model": "typesafe/jev-1.16",
            "answers": {
                "spec_conflict": { "type": "noul", "probability": 0.91 },
                "authority": {
                    "type": "choice",
                    "choice": "reference_code",
                    "probabilities": { "user_spec": 0.08, "reference_code": 0.87, "agent_inference": 0.05 }
                },
                "tight_dilemma": {
                    "type": "choice",
                    "choice": "same_phase",
                    "probabilities": { "same_phase": 0.52, "other_phase": 0.48 }
                },
                "trail_quality": { "type": "score", "score": 2.4, "probabilities": { "1": 0.1, "2": 0.4, "3": 0.5 } },
                "score_no_dist": { "type": "score", "score": 1.8 },
                "blocked_q": { "type": "refusal" },
                "future_q": { "type": "extract_date", "value": "2026-12-20" }
            },
            "usage": { "input_tokens": 120, "output_tokens": 0, "cost": 0.000002 }
        }"#;

        let parsed: DecisionResponse = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.model.as_deref(), Some("typesafe/jev-1.16"));
        assert_eq!(parsed.usage.unwrap().output_tokens, 0);

        let conflict = parsed.answers["spec_conflict"].as_noul().unwrap();
        assert!((conflict - 0.91).abs() < 1e-6);

        let (auth, _) = parsed.answers["authority"].as_choice().unwrap();
        assert_eq!(auth, "reference_code");
        let auth_margin = parsed.answers["authority"].choice_margin().unwrap();
        assert!((auth_margin - 0.79).abs() < 1e-6);

        let dilemma_margin = parsed.answers["tight_dilemma"].choice_margin().unwrap();
        assert!((dilemma_margin - 0.04).abs() < 1e-6);

        assert!(matches!(parsed.answers["trail_quality"], DecisionAnswer::Score { probabilities: Some(_), .. }));
        assert!(matches!(parsed.answers["score_no_dist"], DecisionAnswer::Score { probabilities: None, .. }));
        assert!(matches!(parsed.answers["blocked_q"], DecisionAnswer::Refusal));
        assert!(matches!(parsed.answers["future_q"], DecisionAnswer::Unknown));
    }

    #[test]
    fn choice_margin_returns_none_with_single_option() {
        let a = DecisionAnswer::Choice {
            choice: "only".into(),
            probabilities: HashMap::from([("only".into(), 1.0)]),
        };
        assert_eq!(a.choice_margin(), None);
    }
}
