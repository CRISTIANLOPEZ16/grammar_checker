use std::env;

use async_trait::async_trait;
use grammar_core::domain::CheckResult;
use grammar_core::errors::AppError;
use grammar_core::ports::llm_strategy::LlmStrategy;
use grammar_core::AppResult;
use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::llms::common::{build_llm_prompt, parse_llm_json_result};

const DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";
const DEFAULT_MODEL: &str = "gpt-4o-mini";

#[derive(Debug, Clone)]
pub struct OpenAiStrategy {
    client: Client,
    endpoint: String,
    api_key: String,
    model: String,
}

impl OpenAiStrategy {
    pub fn from_env() -> AppResult<Self> {
        let api_key = env::var("OPENAI_API_KEY").map_err(|_| {
            AppError::Internal("OPENAI_API_KEY is required when using OpenAI strategy".to_string())
        })?;

        let base_url = env::var("OPENAI_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_string());

        let model = env::var("OPENAI_MODEL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_MODEL.to_string());

        Ok(Self::new(base_url, api_key, model))
    }

    pub fn new(base_url: String, api_key: String, model: String) -> Self {
        let endpoint = format!("{}/chat/completions", base_url.trim_end_matches('/'));
        Self { client: Client::new(), endpoint, api_key, model }
    }
}

#[async_trait]
impl LlmStrategy for OpenAiStrategy {
    fn provider_name(&self) -> &'static str {
        "openai"
    }

    async fn check_text(&self, text: &str, language: Option<&str>) -> AppResult<CheckResult> {
        let prompt = build_llm_prompt(text, language);
        let body = OpenAiChatRequest {
            model: self.model.clone(),
            messages: vec![
                OpenAiMessage {
                    role: "system".to_string(),
                    content: "Return JSON only. Do not include markdown.".to_string(),
                },
                OpenAiMessage { role: "user".to_string(), content: prompt },
            ],
            temperature: 0.0,
        };

        let response = self
            .client
            .post(&self.endpoint)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|error| AppError::GrammarEngine(format!("OpenAI request failed: {error}")))?;

        let status = response.status();
        if !status.is_success() {
            let body = response
                .text()
                .await
                .unwrap_or_else(|_| "unable to read response body".to_string());
            return Err(AppError::GrammarEngine(format!(
                "OpenAI returned non-success status {status}: {body}"
            )));
        }

        let payload = response.json::<OpenAiChatResponse>().await.map_err(|error| {
            AppError::GrammarEngine(format!("OpenAI response decode failed: {error}"))
        })?;

        let content =
            payload.choices.first().map(|choice| choice.message.content.as_str()).ok_or_else(
                || AppError::GrammarEngine("OpenAI response did not contain choices".to_string()),
            )?;

        parse_llm_json_result(content, text)
    }
}

#[derive(Debug, Serialize)]
struct OpenAiChatRequest {
    model: String,
    messages: Vec<OpenAiMessage>,
    temperature: f32,
}

#[derive(Debug, Serialize)]
struct OpenAiMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct OpenAiChatResponse {
    #[serde(default)]
    choices: Vec<OpenAiChoice>,
}

#[derive(Debug, Deserialize)]
struct OpenAiChoice {
    message: OpenAiAssistantMessage,
}

#[derive(Debug, Deserialize)]
struct OpenAiAssistantMessage {
    content: String,
}
