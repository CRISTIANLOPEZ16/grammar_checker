use async_trait::async_trait;

use crate::domain::CheckResult;
use crate::AppResult;

#[async_trait]
pub trait GrammarEngine: Send + Sync {
    async fn check_text(&self, text: &str, language: Option<&str>) -> AppResult<CheckResult>;
}
