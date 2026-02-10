use std::env;

use async_trait::async_trait;
use grammar_core::domain::CheckResult;
use grammar_core::errors::AppError;
use grammar_core::ports::llm_strategy::LlmStrategy;
use grammar_core::AppResult;
use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::llms::common::{build_llm_prompt, parse_llm_json_result};

const DEFAULT_BASE_URL: &str = "http://localhost:11434";
const DEFAULT_MODEL: &str = "llama3.1:8b";

#[derive(Debug, Clone)]
pub struct LocalModelStrategy {
    client: Client,
    endpoint: String,
    model: String,
}

impl LocalModelStrategy {
    pub fn from_env() -> Self {
        let base_url = env::var("LOCAL_MODEL_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_string());

        let model = env::var("LOCAL_MODEL_NAME")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_MODEL.to_string());

        Self::new(base_url, model)
    }

    pub fn new(base_url: String, model: String) -> Self {
        let endpoint = format!("{}/api/generate", base_url.trim_end_matches('/'));
        Self { client: Client::new(), endpoint, model }
    }
}

#[async_trait]
impl LlmStrategy for LocalModelStrategy {
    fn provider_name(&self) -> &'static str {
        "local_model"
    }

    async fn check_text(&self, text: &str, language: Option<&str>) -> AppResult<CheckResult> {
        let prompt = build_llm_prompt(text, language);
        let body = LocalModelRequest {
            model: self.model.clone(),
            prompt,
            stream: false,
            format: Some("json".to_string()),
        };

        let response =
            self.client.post(&self.endpoint).json(&body).send().await.map_err(|error| {
                AppError::GrammarEngine(format!("Local model request failed: {error}"))
            })?;

        let status = response.status();
        if !status.is_success() {
            let body = response
                .text()
                .await
                .unwrap_or_else(|_| "unable to read response body".to_string());
            return Err(AppError::GrammarEngine(format!(
                "Local model returned non-success status {status}: {body}"
            )));
        }

        let payload = response.json::<LocalModelResponse>().await.map_err(|error| {
            AppError::GrammarEngine(format!("Local model response decode failed: {error}"))
        })?;

        parse_llm_json_result(&payload.response, text)
    }
}

#[derive(Debug, Serialize)]
struct LocalModelRequest {
    model: String,
    prompt: String,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    format: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LocalModelResponse {
    response: String,
}
