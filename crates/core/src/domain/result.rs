use serde::{Deserialize, Serialize};

use crate::domain::Issue;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckResult {
    pub text: String,
    pub issues: Vec<Issue>,
    pub is_correct: bool,
}
