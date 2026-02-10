use grammar_core::domain::{CheckResult, Issue};
use grammar_core::errors::AppError;
use grammar_core::AppResult;
use serde::Deserialize;

const SYSTEM_INSTRUCTION: &str = "You are a grammar checker. Return JSON only.";

#[derive(Debug, Deserialize)]
struct LlmCheckPayload {
    #[serde(default)]
    is_correct: Option<bool>,
    #[serde(default)]
    issues: Vec<LlmIssuePayload>,
}

#[derive(Debug, Deserialize)]
struct LlmIssuePayload {
    start: usize,
    end: usize,
    message: String,
    suggestion: Option<String>,
    rule_id: Option<String>,
}

pub fn build_llm_prompt(text: &str, language: Option<&str>) -> String {
    let language = language.map(str::trim).filter(|value| !value.is_empty()).unwrap_or("en-US");

    format!(
        "{SYSTEM_INSTRUCTION}
Analyze the input text and return exactly this JSON schema:
{{\"is_correct\": boolean, \"issues\": [{{\"start\": number, \"end\": number, \"message\": string, \"suggestion\": string|null, \"rule_id\": string|null}}]}}
Use character offsets for start/end.
Language: {language}
Text: {text}"
    )
}

pub fn parse_llm_json_result(raw: &str, original_text: &str) -> AppResult<CheckResult> {
    let json_candidate = extract_json_candidate(raw);
    let payload: LlmCheckPayload = serde_json::from_str(json_candidate).map_err(|error| {
        AppError::GrammarEngine(format!("LLM response is not valid JSON payload: {error}"))
    })?;

    let issues = payload
        .issues
        .into_iter()
        .map(|issue| Issue {
            start: issue.start,
            end: issue.end,
            message: issue.message,
            suggestion: issue.suggestion,
            rule_id: issue.rule_id,
        })
        .collect::<Vec<_>>();

    let is_correct = payload.is_correct.unwrap_or_else(|| issues.is_empty());

    Ok(CheckResult { text: original_text.to_string(), is_correct, issues })
}

fn extract_json_candidate(raw: &str) -> &str {
    let trimmed = raw.trim();

    if let Some(without_fence) = trimmed.strip_prefix("```") {
        let without_lang = match without_fence.find('\n') {
            Some(new_line_index) => &without_fence[new_line_index + 1..],
            None => without_fence,
        };

        if let Some(end_fence_index) = without_lang.rfind("```") {
            return without_lang[..end_fence_index].trim();
        }
    }

    trimmed
}
