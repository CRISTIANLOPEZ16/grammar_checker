use grammar_core::usecases::check_text::CheckTextUseCase;

#[derive(Clone)]
pub struct AppState {
    pub check_text_use_case: CheckTextUseCase,
}
