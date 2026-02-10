use std::sync::Arc;

use crate::domain::CheckResult;
use crate::errors::AppError;
use crate::ports::grammar_engine::GrammarEngine;
use crate::AppResult;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckTextInput {
    pub text: String,
    pub language: Option<String>,
}

#[derive(Clone)]
pub struct CheckTextUseCase {
    grammar_engine: Arc<dyn GrammarEngine>,
}

impl CheckTextUseCase {
    pub fn new(grammar_engine: Arc<dyn GrammarEngine>) -> Self {
        Self { grammar_engine }
    }

    pub async fn execute(&self, input: CheckTextInput) -> AppResult<CheckResult> {
        if input.text.trim().is_empty() {
            return Err(AppError::Validation("text must not be empty".to_string()));
        }

        self.grammar_engine.check_text(&input.text, input.language.as_deref()).await
    }
}
