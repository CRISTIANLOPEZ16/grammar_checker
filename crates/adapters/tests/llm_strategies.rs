use grammar_adapters::llms::gemini::GeminiStrategy;
use grammar_adapters::llms::local_model::LocalModelStrategy;
use grammar_adapters::llms::openai::OpenAiStrategy;
use grammar_core::ports::llm_strategy::LlmStrategy;
use httpmock::Method::POST;
use httpmock::MockServer;

#[tokio::test]
async fn openai_strategy_parses_json_content_from_chat_completion() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(POST).path("/chat/completions");
        then.status(200).header("content-type", "application/json").body(
            r#"{
              "choices": [
                {
                  "message": {
                    "content": "{\"is_correct\": false, \"issues\": [{\"start\": 0, \"end\": 3, \"message\": \"Fix this\", \"suggestion\": \"The\", \"rule_id\": \"OPENAI_RULE\"}]}"
                  }
                }
              ]
            }"#,
        );
    });

    let strategy =
        OpenAiStrategy::new(server.base_url(), "test-key".to_string(), "test-model".to_string());
    let result = strategy
        .check_text("teh sentence", Some("en-US"))
        .await
        .expect("openai strategy should parse valid response");

    mock.assert();
    assert!(!result.is_correct);
    assert_eq!(result.issues.len(), 1);
    assert_eq!(result.issues[0].rule_id.as_deref(), Some("OPENAI_RULE"));
}

#[tokio::test]
async fn gemini_strategy_parses_candidate_text() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(POST).path("/models/test-model:generateContent");
        then.status(200).header("content-type", "application/json").body(
            r#"{
              "candidates": [
                {
                  "content": {
                    "parts": [
                      {
                        "text": "{\"is_correct\": true, \"issues\": []}"
                      }
                    ]
                  }
                }
              ]
            }"#,
        );
    });

    let strategy =
        GeminiStrategy::new(server.base_url(), "test-model".to_string(), "test-key".to_string());
    let result = strategy
        .check_text("clean sentence", Some("en-US"))
        .await
        .expect("gemini strategy should parse valid response");

    mock.assert();
    assert!(result.is_correct);
    assert!(result.issues.is_empty());
}

#[tokio::test]
async fn local_model_strategy_parses_generate_response() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(POST).path("/api/generate");
        then.status(200).header("content-type", "application/json").body(
            r#"{
              "response": "{\"is_correct\": false, \"issues\": [{\"start\": 5, \"end\": 8, \"message\": \"Potential typo\", \"suggestion\": \"the\", \"rule_id\": \"LOCAL_RULE\"}]}"
            }"#,
        );
    });

    let strategy = LocalModelStrategy::new(server.base_url(), "local-test-model".to_string());
    let result = strategy
        .check_text("this teh sample", Some("en-US"))
        .await
        .expect("local strategy should parse valid response");

    mock.assert();
    assert!(!result.is_correct);
    assert_eq!(result.issues.len(), 1);
    assert_eq!(result.issues[0].suggestion.as_deref(), Some("the"));
}
