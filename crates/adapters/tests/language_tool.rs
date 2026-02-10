use grammar_adapters::grammars::language_tool::{LanguageToolConfig, LanguageToolEngine};
use grammar_core::ports::grammar_engine::GrammarEngine;
use httpmock::Method::POST;
use httpmock::MockServer;

#[tokio::test]
async fn check_text_maps_languagetool_matches_into_domain_issues() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(POST).path("/v2/check");
        then.status(200).header("content-type", "application/json").body(
            r#"{
                  "matches": [
                    {
                      "message": "Possible spelling mistake found",
                      "offset": 8,
                      "length": 3,
                      "replacements": [{ "value": "the" }],
                      "rule": { "id": "MORFOLOGIK_RULE_EN_US" }
                    }
                  ]
                }"#,
        );
    });

    let config = LanguageToolConfig {
        base_url: server.base_url(),
        default_language: Some("en-US".to_string()),
    };
    let engine = LanguageToolEngine::new(config);

    let result = engine
        .check_text("this is teh sample", None)
        .await
        .expect("language tool adapter should parse success response");

    mock.assert();
    assert!(!result.is_correct);
    assert_eq!(result.issues.len(), 1);
    assert_eq!(result.issues[0].start, 8);
    assert_eq!(result.issues[0].end, 11);
    assert_eq!(result.issues[0].suggestion.as_deref(), Some("the"));
    assert_eq!(result.issues[0].rule_id.as_deref(), Some("MORFOLOGIK_RULE_EN_US"));
}

#[tokio::test]
async fn check_text_returns_error_for_non_success_http_status() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(POST).path("/v2/check");
        then.status(500).header("content-type", "application/json").body("{}");
    });

    let config = LanguageToolConfig { base_url: server.base_url(), default_language: None };
    let engine = LanguageToolEngine::new(config);

    let error = engine
        .check_text("any text", Some("en-US"))
        .await
        .expect_err("language tool adapter should fail on non-success status");

    mock.assert();
    assert!(
        error.to_string().contains("LanguageTool returned non-success status"),
        "unexpected error: {error}"
    );
}
