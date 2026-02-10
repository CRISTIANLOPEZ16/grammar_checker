# Grammar Checker (Rust + Tauri)

Small desktop grammar-checker skeleton using Clean Architecture.

## View

Flow:

1. Tauri command (`apps/desktop/src-tauri/src/commands/v1/check.rs`)
2. Use case (`crates/core/src/usecases/check_text.rs`)
3. Port (`crates/core/src/ports/grammar_engine.rs`)
4. Adapter implementation (`crates/adapters/src/grammars/*` or `crates/adapters/src/llms/*`)

Main folders:

- `crates/core`: domain, errors, ports, use cases
- `crates/adapters`: grammar adapters + LLM strategies
- `crates/api_contracts`: request/response DTOs
- `apps/desktop/src-tauri`: backend commands, DI, app state

## Engine Selection

Set `GRAMMAR_ENGINE` before launching app:

- `dummy` (default)
- `languagetool`
- `openai` (also supports `openia`)
- `gemini`
- `localmodel`

Selection is wired in:
`apps/desktop/src-tauri/src/di/container.rs`

## Quick Start

```powershell
cargo fmt
cargo check
```

Run adapter tests:

```powershell
cargo test -p grammar_adapters
```

## Steps To Test

### 1. Dummy engine (no external service)

```powershell
$env:GRAMMAR_ENGINE = "dummy"
cargo run -p grammar_checker_desktop
```

Expected: app boots, no provider/API key needed.

### 2. LanguageTool engine

Make sure a LanguageTool server is running (default URL: `http://localhost:8010`), then:

```powershell
$env:GRAMMAR_ENGINE = "languagetool"
$env:LANGUAGETOOL_BASE_URL = "http://localhost:8010"
$env:LANGUAGETOOL_DEFAULT_LANGUAGE = "en-US"
cargo run -p grammar_checker_desktop
```

### 3. OpenAI strategy

```powershell
$env:GRAMMAR_ENGINE = "openai"
$env:OPENAI_API_KEY = "<your-key>"
$env:OPENAI_MODEL = "gpt-4o-mini"
cargo run -p grammar_checker_desktop
```

### 4. Gemini strategy

```powershell
$env:GRAMMAR_ENGINE = "gemini"
$env:GEMINI_API_KEY = "<your-key>"
$env:GEMINI_MODEL = "gemini-1.5-flash"
cargo run -p grammar_checker_desktop
```

### 5. Local model strategy

For Ollama-compatible endpoint:

```powershell
$env:GRAMMAR_ENGINE = "localmodel"
$env:LOCAL_MODEL_BASE_URL = "http://localhost:11434"
$env:LOCAL_MODEL_NAME = "llama3.1:8b"
cargo run -p grammar_checker_desktop
```

## Focused Tests

Run only LanguageTool adapter tests:

```powershell
cargo test -p grammar_adapters language_tool
```

Run only LLM strategy tests:

```powershell
cargo test -p grammar_adapters llm_strategies
```
