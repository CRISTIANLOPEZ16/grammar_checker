use std::collections::HashMap;
use std::env;

use async_trait::async_trait;
use grammar_core::domain::{CheckResult, Issue};
use grammar_core::errors::AppError;
use grammar_core::ports::grammar_engine::GrammarEngine;
use grammar_core::AppResult;
use reqwest::Client;
use serde::Deserialize;

const DEFAULT_BASE_URL: &str = "http://localhost:8010";
const DEFAULT_CHECK_PATH: &str = "/v2/check";

#[derive(Debug, Clone)]
pub struct LanguageToolConfig {
    pub base_url: String,
    pub default_language: Option<String>,
}

impl LanguageToolConfig {
    pub fn from_env() -> Self {
        let base_url = env::var("LANGUAGETOOL_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_string());

        let default_language = env::var("LANGUAGETOOL_DEFAULT_LANGUAGE").ok().and_then(|value| {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        });

        Self { base_url, default_language }
    }
}

#[derive(Debug, Clone)]
pub struct LanguageToolEngine {
    client: Client,
    endpoint: String,
    default_language: Option<String>,
}

impl LanguageToolEngine {
    pub fn new(config: LanguageToolConfig) -> Self {
        let endpoint = build_check_endpoint(&config.base_url);
        Self { client: Client::new(), endpoint, default_language: config.default_language }
    }
}

#[async_trait]
impl GrammarEngine for LanguageToolEngine {
    async fn check_text(&self, text: &str, language: Option<&str>) -> AppResult<CheckResult> {
        let resolved_language = language
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| self.default_language.clone())
            .unwrap_or_else(|| "en-US".to_string());

        let mut payload: HashMap<&str, String> = HashMap::new();
        payload.insert("text", text.to_string());
        payload.insert("language", resolved_language);

        let response =
            self.client.post(&self.endpoint).form(&payload).send().await.map_err(|error| {
                AppError::GrammarEngine(format!("LanguageTool request failed: {error}"))
            })?;

        let status = response.status();
        if !status.is_success() {
            return Err(AppError::GrammarEngine(format!(
                "LanguageTool returned non-success status: {status}"
            )));
        }

        let body = response.json::<LanguageToolCheckResponse>().await.map_err(|error| {
            AppError::GrammarEngine(format!("LanguageTool response decode failed: {error}"))
        })?;

        let issues = body
            .matches
            .into_iter()
            .map(|entry| {
                let suggestion =
                    entry.replacements.first().map(|candidate| candidate.value.clone());
                let end = entry.offset.saturating_add(entry.length);

                Issue {
                    start: entry.offset,
                    end,
                    message: entry.message,
                    suggestion,
                    rule_id: entry.rule.map(|rule| rule.id),
                }
            })
            .collect::<Vec<_>>();

        Ok(CheckResult { text: text.to_string(), is_correct: issues.is_empty(), issues })
    }
}

fn build_check_endpoint(base_url: &str) -> String {
    let trimmed = base_url.trim();
    let normalized = if trimmed.is_empty() { DEFAULT_BASE_URL } else { trimmed };

    if normalized.ends_with(DEFAULT_CHECK_PATH) {
        normalized.to_string()
    } else {
        format!("{}/v2/check", normalized.trim_end_matches('/'))
    }
}

#[derive(Debug, Deserialize)]
struct LanguageToolCheckResponse {
    #[serde(default)]
    matches: Vec<LanguageToolMatch>,
}

#[derive(Debug, Deserialize)]
struct LanguageToolMatch {
    offset: usize,
    length: usize,
    message: String,
    #[serde(default)]
    replacements: Vec<LanguageToolReplacement>,
    rule: Option<LanguageToolRule>,
}

#[derive(Debug, Deserialize)]
struct LanguageToolReplacement {
    value: String,
}

#[derive(Debug, Deserialize)]
struct LanguageToolRule {
    id: String,
}
