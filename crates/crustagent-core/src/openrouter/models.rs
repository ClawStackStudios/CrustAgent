use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct OpenRouterModelsResponse {
    #[serde(default)]
    pub data: Vec<RawOpenRouterModel>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RawOpenRouterModel {
    pub id: String,
    pub name: String,
    pub context_length: Option<u64>,
    #[serde(default)]
    pub supported_parameters: Option<Vec<String>>,
    pub pricing: Option<RawModelPricing>,
    pub top_provider: Option<RawTopProvider>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RawModelPricing {
    pub prompt: Option<String>,
    pub completion: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RawTopProvider {
    pub context_length: Option<u64>,
    pub max_completion_tokens: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub context_length: u64,
    pub max_completion_tokens: Option<u64>,
    pub supports_tools: bool,
    pub supports_reasoning: bool,
    pub prompt_price_per_m: Option<f64>,
    pub completion_price_per_m: Option<f64>,
    pub is_free: bool,
}

impl RawOpenRouterModel {
    pub fn into_model_info(self) -> ModelInfo {
        let params = self.supported_parameters.unwrap_or_default();
        let supports_tools = params.iter().any(|p| p == "tools");
        let supports_reasoning = params
            .iter()
            .any(|p| p == "reasoning" || p == "include_reasoning");

        let context_length = self
            .top_provider
            .as_ref()
            .and_then(|tp| tp.context_length)
            .or(self.context_length)
            .filter(|&c| c > 0)
            .unwrap_or(32_768);

        let max_completion_tokens = self
            .top_provider
            .as_ref()
            .and_then(|tp| tp.max_completion_tokens);

        let prompt_price_per_m = self
            .pricing
            .as_ref()
            .and_then(|p| p.prompt.as_deref())
            .and_then(parse_price_per_million);
        let completion_price_per_m = self
            .pricing
            .as_ref()
            .and_then(|p| p.completion.as_deref())
            .and_then(parse_price_per_million);

        let is_free = prompt_price_per_m == Some(0.0) && completion_price_per_m == Some(0.0);

        ModelInfo {
            id: self.id,
            name: self.name,
            context_length,
            max_completion_tokens,
            supports_tools,
            supports_reasoning,
            prompt_price_per_m,
            completion_price_per_m,
            is_free,
        }
    }
}

fn parse_price_per_million(raw: &str) -> Option<f64> {
    let val: f64 = raw.trim().parse().ok()?;
    if !val.is_finite() || val < 0.0 {
        return None;
    }
    Some((val * 1_000_000.0 * 10_000.0).round() / 10_000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_openrouter_models_and_handles_dynamic_negative_pricing() {
        let payload = r#"{
            "data": [
                {
                    "id": "anthropic/claude-sonnet-4",
                    "name": "Claude Sonnet 4",
                    "context_length": 200000,
                    "supported_parameters": ["tools", "reasoning"],
                    "pricing": {"prompt": "0.000003", "completion": "0.000015"},
                    "top_provider": {"context_length": 200000, "max_completion_tokens": 64000}
                },
                {
                    "id": "openrouter/auto",
                    "name": "Auto Router",
                    "context_length": null,
                    "supported_parameters": null,
                    "pricing": {"prompt": "-1", "completion": "-1"}
                }
            ]
        }"#;
        let parsed: OpenRouterModelsResponse = serde_json::from_str(payload).unwrap();
        let models: Vec<ModelInfo> = parsed.data.into_iter().map(|m| m.into_model_info()).collect();
        assert_eq!(models.len(), 2);
        assert!(models[0].supports_tools);
        assert!(models[0].supports_reasoning);
        assert_eq!(models[0].prompt_price_per_m, Some(3.0));
        assert_eq!(models[0].completion_price_per_m, Some(15.0));

        assert_eq!(models[1].context_length, 32_768);
        assert_eq!(models[1].prompt_price_per_m, None);
        assert!(!models[1].supports_tools);
    }
}
