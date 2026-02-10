use grammar_api_contracts::v1::requests::CheckTextV1Request;
use grammar_api_contracts::v1::responses::{CheckTextV1Response, ErrorResponseV1, IssueDto};
use grammar_core::errors::AppError;
use grammar_core::usecases::check_text::CheckTextInput;
use tauri::State;

use crate::state::AppState;

#[tauri::command]
pub async fn check_text_v1(
    state: State<'_, AppState>,
    request: CheckTextV1Request,
) -> Result<CheckTextV1Response, ErrorResponseV1> {
    let input = CheckTextInput { text: request.text, language: request.language };

    let result = state.check_text_use_case.execute(input).await.map_err(map_app_error)?;

    let issues = result
        .issues
        .into_iter()
        .map(|issue| IssueDto {
            start: issue.start,
            end: issue.end,
            message: issue.message,
            suggestion: issue.suggestion,
            rule_id: issue.rule_id,
        })
        .collect();

    Ok(CheckTextV1Response { is_correct: result.is_correct, issues })
}

fn map_app_error(error: AppError) -> ErrorResponseV1 {
    match error {
        AppError::Validation(message) => {
            ErrorResponseV1 { code: "validation_error".to_string(), message }
        }
        AppError::GrammarEngine(message) => {
            ErrorResponseV1 { code: "grammar_engine_error".to_string(), message }
        }
        AppError::Internal(message) => {
            ErrorResponseV1 { code: "internal_error".to_string(), message }
        }
    }
}
