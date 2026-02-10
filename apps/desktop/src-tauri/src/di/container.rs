use std::env;
use std::sync::Arc;

use grammar_adapters::grammars::dummy::DummyLanguageEngine;
use grammar_adapters::grammars::language_tool::{LanguageToolConfig, LanguageToolEngine};
use grammar_adapters::llms::{LlmGrammarEngine, LlmProviderKind};
use grammar_core::ports::grammar_engine::GrammarEngine;
use grammar_core::usecases::check_text::CheckTextUseCase;

use crate::state::AppState;

pub fn build_app_state() -> AppState {
    let grammar_engine = build_grammar_engine();
    let check_text_use_case = CheckTextUseCase::new(grammar_engine);

    AppState { check_text_use_case }
}

fn build_grammar_engine() -> Arc<dyn GrammarEngine> {
    let selected_engine = env::var("GRAMMAR_ENGINE")
        .ok()
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_else(|| "dummy".to_string());

    match selected_engine.as_str() {
        "languagetool" | "language_tool" => {
            let config = LanguageToolConfig::from_env();
            Arc::new(LanguageToolEngine::new(config))
        }
        "openai" | "open_ai" | "openia" => build_llm_engine(LlmProviderKind::OpenAi),
        "gemini" => build_llm_engine(LlmProviderKind::Gemini),
        "localmodel" | "local_model" | "local" => build_llm_engine(LlmProviderKind::LocalModel),
        "dummy" => Arc::new(DummyLanguageEngine::new()),
        other => {
            eprintln!("Unknown GRAMMAR_ENGINE '{other}', falling back to dummy");
            Arc::new(DummyLanguageEngine::new())
        }
    }
}

fn build_llm_engine(kind: LlmProviderKind) -> Arc<dyn GrammarEngine> {
    match LlmGrammarEngine::from_kind(kind) {
        Ok(engine) => Arc::new(engine),
        Err(error) => {
            eprintln!("Failed to initialize LLM strategy: {error}. Falling back to dummy.");
            Arc::new(DummyLanguageEngine::new())
        }
    }
}
