mod common;

use std::collections::BTreeMap;

use cch_practice_cli::catalog::catalog;
use cch_practice_cli::client::RequestBody;
use cch_practice_cli::commands::call::{CallArgs, call};
use cch_practice_cli::error::CliError;
use common::{TEST_INTEGRATOR_KEY, client_for};
use serde_json::json;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn values(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
        .collect()
}

#[tokio::test]
async fn get_operation_sends_bearer_token_and_integrator_key() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/FirmService/v1.0/Firm/FirmOffices"))
        .and(header("authorization", "Bearer TEST_TOKEN_0"))
        .and(header("IntegratorKey", TEST_INTEGRATOR_KEY))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"OfficeName": "Main"}])))
        .expect(1)
        .mount(&server)
        .await;

    let api = catalog().find_api("firm").unwrap();
    let operation = api
        .find_operation("get-all-firm-offices-within-the-firm")
        .unwrap();
    let result = call(&client_for(&server), api, operation, CallArgs::default())
        .await
        .unwrap();
    assert_eq!(result, json!([{"OfficeName": "Main"}]));
}

#[tokio::test]
async fn post_operation_sends_the_json_body_and_template_query() {
    let server = MockServer::start().await;
    let search_body = json!({"Filters": [], "PageIndex": 1, "PageSize": 50});
    Mock::given(method("POST"))
        .and(path("/api/ClientService/v1.0/Client"))
        .and(query_param("action", "Search"))
        .and(body_json(&search_body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"Clients": []})))
        .expect(1)
        .mount(&server)
        .await;

    let api = catalog().find_api("client").unwrap();
    let operation = api
        .find_operation("search-clients-based-on-search-parameters")
        .unwrap();
    let args = CallArgs {
        values: values(&[("action", "Search")]),
        body: Some(RequestBody::Json(search_body)),
        ..CallArgs::default()
    };
    let result = call(&client_for(&server), api, operation, args)
        .await
        .unwrap();
    assert_eq!(result, json!({"Clients": []}));
}

#[tokio::test]
async fn apis_on_the_apim_key_header_send_that_header_instead() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/eventSubscriptions/v1/subscription/sub-1"))
        .and(header("Ocp-Apim-Subscription-Key", TEST_INTEGRATOR_KEY))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "sub-1"})))
        .expect(1)
        .mount(&server)
        .await;

    let api = catalog().find_api("event-subscription").unwrap();
    let operation = api.find_operation("GetSubscriptionDetails").unwrap();
    let args = CallArgs {
        values: values(&[("subscription-id", "sub-1")]),
        ..CallArgs::default()
    };
    call(&client_for(&server), api, operation, args)
        .await
        .unwrap();
    let request = &server.received_requests().await.unwrap()[0];
    assert!(!request.headers.contains_key("IntegratorKey"));
}

#[tokio::test]
async fn odata_style_query_parameters_keep_their_dollar_names() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/taxservices/oiptax/api/v1/Returns"))
        .and(query_param("$filter", "TaxYear eq 2025"))
        .and(query_param("$orderby", "ClientID"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"value": []})))
        .expect(1)
        .mount(&server)
        .await;

    let api = catalog().find_api("tax").unwrap();
    let operation = api.find_operation("get-returns").unwrap();
    let args = CallArgs {
        values: values(&[("filter", "TaxYear eq 2025"), ("orderby", "ClientID")]),
        ..CallArgs::default()
    };
    call(&client_for(&server), api, operation, args)
        .await
        .unwrap();
}

#[tokio::test]
async fn binary_download_is_written_to_the_output_file() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/DocumentService/v1.0/Document/doc-guid"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(vec![0x25, 0x50, 0x44, 0x46, 0xff], "application/pdf"),
        )
        .mount(&server)
        .await;

    let dir = tempfile::tempdir().unwrap();
    let output_path = dir.path().join("document.pdf");
    let api = catalog().find_api("document").unwrap();
    let operation = api
        .find_operation("download-the-document-based-on-document-guid")
        .unwrap();
    let args = CallArgs {
        values: values(&[("documentguid", "doc-guid")]),
        output: Some(output_path.clone()),
        ..CallArgs::default()
    };
    let result = call(&client_for(&server), api, operation, args)
        .await
        .unwrap();
    assert_eq!(result["bytes"], 5);
    assert_eq!(result["contentType"], "application/pdf");
    assert_eq!(
        std::fs::read(&output_path).unwrap(),
        [0x25, 0x50, 0x44, 0x46, 0xff]
    );
}

#[tokio::test]
async fn unlisted_api_operation_sends_its_declared_header() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/workflow/v1/firm/tasktype"))
        .and(header("X-Tenant-Id", "tenant-1"))
        .and(header("IntegratorKey", TEST_INTEGRATOR_KEY))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"taskTypeId": 1}])))
        .expect(1)
        .mount(&server)
        .await;

    let api = catalog().find_api("workflow-integration").unwrap();
    let operation = api.find_operation("get-v1-firm-tasktype").unwrap();
    let args = CallArgs {
        values: values(&[("x-tenant-id", "tenant-1")]),
        ..CallArgs::default()
    };
    let result = call(&client_for(&server), api, operation, args)
        .await
        .unwrap();
    assert_eq!(result, json!([{"taskTypeId": 1}]));
}

#[tokio::test]
async fn missing_required_header_fails_before_any_request() {
    let server = MockServer::start().await;
    let api = catalog().find_api("workflow-integration").unwrap();
    let operation = api.find_operation("get-v1-firm-tasktype").unwrap();
    let result = call(&client_for(&server), api, operation, CallArgs::default()).await;
    assert!(matches!(result, Err(CliError::Usage(_))));
    assert_eq!(server.received_requests().await.unwrap().len(), 0);
}

#[tokio::test]
async fn missing_path_parameter_fails_before_any_request() {
    let server = MockServer::start().await;
    let api = catalog().find_api("billing").unwrap();
    let operation = api
        .find_operation("get-current-balance-and-invoice-details")
        .unwrap();
    let result = call(&client_for(&server), api, operation, CallArgs::default()).await;
    assert!(matches!(result, Err(CliError::Usage(_))));
    assert_eq!(server.received_requests().await.unwrap().len(), 0);
}

#[tokio::test]
async fn request_error_page_served_with_http_200_is_reported_as_a_failure() {
    let server = MockServer::start().await;
    let page = "<html><head><title>Request Error</title></head><body>\
        <p class=\"heading1\">Request Error</p>\
        <p>The server encountered an error processing the request. See server logs for more \
        details.</p></body></html>";
    Mock::given(method("GET"))
        .and(path("/api/FirmService/v1.0/Firm/FirmDetails"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(page, "text/html"))
        .mount(&server)
        .await;

    let api = catalog().find_api("firm").unwrap();
    let operation = api
        .find_operation("get-all-firm-details-within-the-firm")
        .unwrap();
    let Err(CliError::Api {
        status, message, ..
    }) = call(&client_for(&server), api, operation, CallArgs::default()).await
    else {
        panic!("expected an API error");
    };
    assert_eq!(status, 200);
    assert!(message.contains("The server encountered an error processing the request."));
}

#[tokio::test]
async fn api_failure_carries_status_message_and_body() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/StaffService/v1.0/staff/profile"))
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({
            "statusCode": 403,
            "message": "Out of call volume quota.",
        })))
        .mount(&server)
        .await;

    let api = catalog().find_api("staff").unwrap();
    let operation = api
        .find_operation("get-logged-in-user-staff-details")
        .unwrap();
    let Err(error) = call(&client_for(&server), api, operation, CallArgs::default()).await else {
        panic!("expected an API error");
    };
    assert_eq!(error.exit_code(), 1);
    let envelope = error.to_json();
    assert_eq!(envelope["status"], 403);
    assert_eq!(envelope["message"], "Out of call volume quota.");
    assert_eq!(envelope["details"][0]["statusCode"], 403);
}

#[tokio::test]
async fn existing_output_file_is_refused_before_anything_is_sent() {
    let server = MockServer::start().await;
    let dir = tempfile::tempdir().unwrap();
    let output_path = dir.path().join("already-here.pdf");
    std::fs::write(&output_path, b"keep me").unwrap();

    let api = catalog().find_api("document").unwrap();
    let operation = api
        .find_operation("download-the-document-based-on-document-guid")
        .unwrap();
    let args = CallArgs {
        values: values(&[("documentguid", "doc-guid")]),
        output: Some(output_path.clone()),
        ..CallArgs::default()
    };
    let result = call(&client_for(&server), api, operation, args).await;

    assert!(matches!(result, Err(CliError::Usage(message)) if message.contains("already exists")));
    assert_eq!(server.received_requests().await.unwrap().len(), 0);
    assert_eq!(std::fs::read(&output_path).unwrap(), b"keep me");
}

#[tokio::test]
async fn failed_request_leaves_no_empty_output_file_behind() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/DocumentService/v1.0/Document/doc-guid"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({"message": "not found"})))
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let output_path = dir.path().join("document.pdf");

    let api = catalog().find_api("document").unwrap();
    let operation = api
        .find_operation("download-the-document-based-on-document-guid")
        .unwrap();
    let args = CallArgs {
        values: values(&[("documentguid", "doc-guid")]),
        output: Some(output_path.clone()),
        ..CallArgs::default()
    };
    let result = call(&client_for(&server), api, operation, args).await;

    assert!(matches!(result, Err(CliError::Api { status: 404, .. })));
    assert!(!output_path.exists());
}
