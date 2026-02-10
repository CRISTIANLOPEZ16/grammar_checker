use async_trait::async_trait;

use crate::domain::CheckResult;
use crate::AppResult;

#[async_trait]
pub trait LlmStrategy: Send + Sync {
    fn provider_name(&self) -> &'static str;
    async fn check_text(&self, text: &str, language: Option<&str>) -> AppResult<CheckResult>;
}
