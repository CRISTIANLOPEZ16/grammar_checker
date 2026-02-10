use async_trait::async_trait;
use grammar_core::domain::{CheckResult, Issue};
use grammar_core::ports::grammar_engine::GrammarEngine;
use grammar_core::AppResult;

#[derive(Debug, Default)]
pub struct DummyLanguageEngine;

impl DummyLanguageEngine {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl GrammarEngine for DummyLanguageEngine {
    async fn check_text(&self, text: &str, _language: Option<&str>) -> AppResult<CheckResult> {
        let mut issues = Vec::new();

        if let Some(index) = text.find("teh") {
            issues.push(Issue {
                start: index,
                end: index + 3,
                message: "Possible misspelling detected".to_string(),
                suggestion: Some("the".to_string()),
                rule_id: Some("DUMMY_TEH_RULE".to_string()),
            });
        }

        Ok(CheckResult { text: text.to_string(), is_correct: issues.is_empty(), issues })
    }
}
