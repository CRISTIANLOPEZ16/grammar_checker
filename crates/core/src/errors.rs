use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error, Serialize)]
#[serde(tag = "type", content = "message")]
pub enum AppError {
    #[error("validation error: {0}")]
    Validation(String),
    #[error("grammar engine error: {0}")]
    GrammarEngine(String),
    #[error("internal error: {0}")]
    Internal(String),
}
