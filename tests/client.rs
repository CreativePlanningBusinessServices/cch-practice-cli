mod common;

use cch_practice_cli::catalog::catalog;
use cch_practice_cli::client::{KEY_HEADERS, RequestBody, RequestSpec};
use cch_practice_cli::commands::{graphql, raw};
use cch_practice_cli::error::CliError;
use common::{TEST_INTEGRATOR_KEY, client_for};
use serde_json::json;
use wiremock::matchers::{body_json, body_string, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn get_spec(url: &str) -> RequestSpec<'_> {
    RequestSpec {
        method: reqwest::Method::GET,
        url,
        key_headers: &["IntegratorKey"],
        headers: &[],
        body: None,
    }
}

#[tokio::test]
async fn unauthorized_response_invalidates_the_token_and_retries_once() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/thing"))
        .and(header("authorization", "Bearer TEST_TOKEN_0"))
        .respond_with(ResponseTemplate::new(401))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/thing"))
        .and(header("authorization", "Bearer TEST_TOKEN_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
        .expect(1)
        .mount(&server)
        .await;

    let response = client_for(&server).send(&get_spec("/thing")).await.unwrap();
    assert_eq!(response.json().unwrap(), json!({"ok": true}));
}

#[tokio::test]
async fn persistent_unauthorized_response_is_reported_not_retried_forever() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/thing"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({"message": "Access denied"})))
        .expect(2)
        .mount(&server)
        .await;

    let Err(CliError::Api {
        status, message, ..
    }) = client_for(&server).send(&get_spec("/thing")).await
    else {
        panic!("expected an API error");
    };
    assert_eq!(status, 401);
    assert_eq!(message, "Access denied");
}

#[tokio::test]
async fn rate_limited_request_waits_as_told_and_retries() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/thing"))
        .respond_with(ResponseTemplate::new(429).set_body_json(json!({
            "statusCode": 429,
            "message": "Rate limit is exceeded. Try again in 0 seconds.",
        })))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/thing"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"saved": true})))
        .expect(1)
        .mount(&server)
        .await;

    let body = RequestBody::Json(json!({"a": 1}));
    let response = client_for(&server)
        .send(&RequestSpec {
            method: reqwest::Method::POST,
            url: "/thing",
            key_headers: &["IntegratorKey"],
            headers: &[],
            body: Some(&body),
        })
        .await
        .unwrap();
    assert_eq!(response.json().unwrap(), json!({"saved": true}));
}

#[tokio::test]
async fn server_error_on_a_write_is_never_retried() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/thing"))
        .respond_with(ResponseTemplate::new(500).set_body_string("boom"))
        .expect(1)
        .mount(&server)
        .await;

    let body = RequestBody::Json(json!({"a": 1}));
    let result = client_for(&server)
        .send(&RequestSpec {
            method: reqwest::Method::POST,
            url: "/thing",
            key_headers: &["IntegratorKey"],
            headers: &[],
            body: Some(&body),
        })
        .await;
    assert!(matches!(result, Err(CliError::Api { status: 500, .. })));
}

#[tokio::test]
async fn server_error_on_a_read_is_retried() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/thing"))
        .respond_with(ResponseTemplate::new(503).insert_header("retry-after", "0"))
        .up_to_n_times(2)
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/thing"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
        .expect(1)
        .mount(&server)
        .await;

    let response = client_for(&server).send(&get_spec("/thing")).await.unwrap();
    assert_eq!(response.status, 200);
}

#[tokio::test]
async fn caller_headers_and_raw_bodies_are_sent_as_given() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/upload"))
        .and(header("content-type", "text/xml"))
        .and(header("x-trace", "abc"))
        .and(body_string("<Return/>"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    let body = RequestBody::Raw {
        bytes: b"<Return/>".to_vec(),
        content_type: "text/xml".into(),
    };
    let response = client_for(&server)
        .send(&RequestSpec {
            method: reqwest::Method::POST,
            url: "/upload",
            key_headers: &["IntegratorKey"],
            headers: &[("X-Trace".to_string(), "abc".to_string())],
            body: Some(&body),
        })
        .await
        .unwrap();
    assert_eq!(response.status, 204);
    assert_eq!(response.bytes.len(), 0);
}

#[tokio::test]
async fn raw_request_joins_the_gateway_base_and_sends_both_key_headers() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/practice/invoices/v1/list"))
        .and(query_param("top", "5"))
        .and(header(KEY_HEADERS[0], TEST_INTEGRATOR_KEY))
        .and(header(KEY_HEADERS[1], TEST_INTEGRATOR_KEY))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"value": [1]})))
        .expect(1)
        .mount(&server)
        .await;

    let result = raw::call(
        &client_for(&server),
        reqwest::Method::GET,
        "api/practice/invoices/v1/list",
        &[("top".to_string(), "5".to_string())],
        &[],
        None,
        None,
    )
    .await
    .unwrap();
    assert_eq!(result, json!({"value": [1]}));
}

#[tokio::test]
async fn graphql_query_posts_the_document_to_the_versioned_endpoint() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/audit/engagement/v2"))
        .and(header("Ocp-Apim-Subscription-Key", TEST_INTEGRATOR_KEY))
        .and(body_json(json!({
            "query": "query Q($id: ID!) { engagement(id: $id) { name } }",
            "variables": {"id": "7"},
            "operationName": "Q",
        })))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"data": {"engagement": {"name": "FY25 Audit"}}})),
        )
        .expect(1)
        .mount(&server)
        .await;

    let api = catalog().find_api("audit-engagement-v2").unwrap();
    let result = graphql::query(
        &client_for(&server),
        api,
        "query Q($id: ID!) { engagement(id: $id) { name } }",
        Some(json!({"id": "7"})),
        Some("Q"),
    )
    .await
    .unwrap();
    assert_eq!(result["data"]["engagement"]["name"], "FY25 Audit");
}

#[tokio::test]
async fn unsendable_integrator_key_is_an_auth_error_before_any_request() {
    let server = MockServer::start().await;
    let client = cch_practice_cli::client::PracticeClient::new(
        reqwest::Client::new(),
        &server.uri(),
        std::sync::Arc::new(common::CountingToken::default()),
        "key-with-a\nline-break".to_string(),
    );

    let result = client.send(&get_spec("/thing")).await;

    assert!(matches!(result, Err(CliError::Auth(message)) if message.contains("integrator key")));
    assert_eq!(server.received_requests().await.unwrap().len(), 0);
}

#[tokio::test]
async fn unsendable_content_type_is_a_usage_error_before_any_request() {
    let server = MockServer::start().await;
    let body = RequestBody::Raw {
        bytes: b"<Return/>".to_vec(),
        content_type: "text/xml\r\nX-Injected: 1".into(),
    };

    let result = client_for(&server)
        .send(&RequestSpec {
            method: reqwest::Method::POST,
            url: "/upload",
            key_headers: &["IntegratorKey"],
            headers: &[],
            body: Some(&body),
        })
        .await;

    assert!(matches!(result, Err(CliError::Usage(message)) if message.contains("--content-type")));
    assert_eq!(server.received_requests().await.unwrap().len(), 0);
}
