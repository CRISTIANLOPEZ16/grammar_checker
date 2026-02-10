use std::sync::Arc;

use async_trait::async_trait;
use grammar_core::domain::CheckResult;
use grammar_core::errors::AppError;
use grammar_core::ports::grammar_engine::GrammarEngine;
use grammar_core::ports::llm_strategy::LlmStrategy;
use grammar_core::AppResult;

use crate::llms::gemini::GeminiStrategy;
use crate::llms::local_model::LocalModelStrategy;
use crate::llms::openai::OpenAiStrategy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LlmProviderKind {
    OpenAi,
    Gemini,
    LocalModel,
}

impl LlmProviderKind {
    pub fn from_input(input: &str) -> Option<Self> {
        match input.trim().to_ascii_lowercase().as_str() {
            "openai" | "open_ai" | "openia" => Some(Self::OpenAi),
            "gemini" => Some(Self::Gemini),
            "localmodel" | "local_model" | "local" => Some(Self::LocalModel),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub struct LlmGrammarEngine {
    strategy: Arc<dyn LlmStrategy>,
}

impl LlmGrammarEngine {
    pub fn new(strategy: Arc<dyn LlmStrategy>) -> Self {
        Self { strategy }
    }

    pub fn from_kind(kind: LlmProviderKind) -> AppResult<Self> {
        let strategy: Arc<dyn LlmStrategy> = match kind {
            LlmProviderKind::OpenAi => Arc::new(OpenAiStrategy::from_env()?),
            LlmProviderKind::Gemini => Arc::new(GeminiStrategy::from_env()?),
            LlmProviderKind::LocalModel => Arc::new(LocalModelStrategy::from_env()),
        };

        Ok(Self::new(strategy))
    }

    pub fn provider_name(&self) -> &'static str {
        self.strategy.provider_name()
    }
}

#[async_trait]
impl GrammarEngine for LlmGrammarEngine {
    async fn check_text(&self, text: &str, language: Option<&str>) -> AppResult<CheckResult> {
        self.strategy.check_text(text, language).await.map_err(|error| match error {
            AppError::Validation(message) => AppError::Validation(message),
            AppError::GrammarEngine(message) => AppError::GrammarEngine(format!(
                "{} strategy failed: {message}",
                self.provider_name()
            )),
            AppError::Internal(message) => AppError::Internal(message),
        })
    }
}
