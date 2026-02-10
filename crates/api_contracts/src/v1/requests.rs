use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckTextV1Request {
    pub text: String,
    pub language: Option<String>,
}
