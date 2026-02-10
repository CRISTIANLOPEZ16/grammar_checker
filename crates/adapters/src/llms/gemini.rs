use std::env;

use async_trait::async_trait;
use grammar_core::domain::CheckResult;
use grammar_core::errors::AppError;
use grammar_core::ports::llm_strategy::LlmStrategy;
use grammar_core::AppResult;
use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::llms::common::{build_llm_prompt, parse_llm_json_result};

const DEFAULT_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";
const DEFAULT_MODEL: &str = "gemini-1.5-flash";

#[derive(Debug, Clone)]
pub struct GeminiStrategy {
    client: Client,
    endpoint: String,
}

impl GeminiStrategy {
    pub fn from_env() -> AppResult<Self> {
        let api_key = env::var("GEMINI_API_KEY").map_err(|_| {
            AppError::Internal("GEMINI_API_KEY is required when using Gemini strategy".to_string())
        })?;

        let base_url = env::var("GEMINI_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_string());

        let model = env::var("GEMINI_MODEL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_MODEL.to_string());

        Ok(Self::new(base_url, model, api_key))
    }

    pub fn new(base_url: String, model: String, api_key: String) -> Self {
        let normalized = base_url.trim_end_matches('/');
        let endpoint = format!("{normalized}/models/{model}:generateContent?key={api_key}");
        Self { client: Client::new(), endpoint }
    }
}

#[async_trait]
impl LlmStrategy for GeminiStrategy {
    fn provider_name(&self) -> &'static str {
        "gemini"
    }

    async fn check_text(&self, text: &str, language: Option<&str>) -> AppResult<CheckResult> {
        let prompt = build_llm_prompt(text, language);
        let body = GeminiRequest {
            contents: vec![GeminiContent { parts: vec![GeminiPart { text: prompt }] }],
        };

        let response =
            self.client.post(&self.endpoint).json(&body).send().await.map_err(|error| {
                AppError::GrammarEngine(format!("Gemini request failed: {error}"))
            })?;

        let status = response.status();
        if !status.is_success() {
            let body = response
                .text()
                .await
                .unwrap_or_else(|_| "unable to read response body".to_string());
            return Err(AppError::GrammarEngine(format!(
                "Gemini returned non-success status {status}: {body}"
            )));
        }

        let payload = response.json::<GeminiResponse>().await.map_err(|error| {
            AppError::GrammarEngine(format!("Gemini response decode failed: {error}"))
        })?;

        let content = payload
            .candidates
            .first()
            .and_then(|candidate| candidate.content.parts.first())
            .map(|part| part.text.as_str())
            .ok_or_else(|| {
                AppError::GrammarEngine("Gemini response did not contain text".to_string())
            })?;

        parse_llm_json_result(content, text)
    }
}

#[derive(Debug, Serialize)]
struct GeminiRequest {
    contents: Vec<GeminiContent>,
}

#[derive(Debug, Serialize, Deserialize)]
struct GeminiContent {
    parts: Vec<GeminiPart>,
}

#[derive(Debug, Serialize, Deserialize)]
struct GeminiPart {
    text: String,
}

#[derive(Debug, Deserialize)]
struct GeminiResponse {
    #[serde(default)]
    candidates: Vec<GeminiCandidate>,
}

#[derive(Debug, Deserialize)]
struct GeminiCandidate {
    content: GeminiContent,
}
