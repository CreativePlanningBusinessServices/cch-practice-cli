use std::sync::Arc;

use wiremock::matchers::{body_string_contains, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;
use crate::secrets::MemoryStore;

// base64("client-123:s3cret")
const BASIC_AUTH: &str = "Basic Y2xpZW50LTEyMzpzM2NyZXQ=";

fn store_with_refresh_token(refresh_token: Option<&str>) -> Arc<MemoryStore> {
    let store = Arc::new(MemoryStore::default());
    store
        .set(
            "prod",
            &AccountSecrets {
                client_secret: "s3cret".into(),
                integrator_key: "integrator".into(),
                refresh_token: refresh_token.map(str::to_string),
            },
        )
        .unwrap();
    store
}

fn provider_for(server: &MockServer, store: Arc<MemoryStore>) -> AuthCodeProvider {
    AuthCodeProvider::new(
        reqwest::Client::new(),
        "prod".into(),
        format!("{}/connect/token", server.uri()),
        "client-123".into(),
        store,
        None,
    )
}

#[tokio::test]
async fn refresh_uses_basic_auth_and_persists_the_rotated_refresh_token() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .and(header("authorization", BASIC_AUTH))
        .and(body_string_contains("grant_type=refresh_token"))
        .and(body_string_contains("refresh_token=old-refresh"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "access_token": "fresh-access",
            "expires_in": 3600,
            "token_type": "Bearer",
            "refresh_token": "new-refresh",
        })))
        .expect(1)
        .mount(&server)
        .await;

    let store = store_with_refresh_token(Some("old-refresh"));
    let provider = provider_for(&server, store.clone());

    assert_eq!(provider.access_token().await.unwrap(), "fresh-access");
    // served from the cache: the mock's expect(1) fails the test on a second token request
    assert_eq!(provider.access_token().await.unwrap(), "fresh-access");

    let stored = store.get("prod").unwrap().unwrap();
    assert_eq!(stored.refresh_token.as_deref(), Some("new-refresh"));
    assert_eq!(stored.integrator_key, "integrator");
}

#[tokio::test]
async fn invalidate_forces_the_next_call_to_refresh() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "access_token": "access", "expires_in": 3600, "refresh_token": "next",
        })))
        .expect(2)
        .mount(&server)
        .await;

    let provider = provider_for(&server, store_with_refresh_token(Some("first")));
    provider.access_token().await.unwrap();
    provider.invalidate();
    provider.access_token().await.unwrap();
}

#[tokio::test]
async fn rejected_refresh_is_an_auth_error_that_says_how_to_recover() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .respond_with(
            ResponseTemplate::new(400).set_body_json(serde_json::json!({"error": "invalid_grant"})),
        )
        .mount(&server)
        .await;

    let provider = provider_for(&server, store_with_refresh_token(Some("revoked")));
    let Err(CliError::Auth(message)) = provider.access_token().await else {
        panic!("expected an auth error");
    };
    assert!(message.contains("invalid_grant"));
    assert!(message.contains("account add"));
}

#[tokio::test]
async fn missing_refresh_token_is_an_auth_error_without_a_network_call() {
    let server = MockServer::start().await;
    let provider = provider_for(&server, store_with_refresh_token(None));
    assert!(matches!(
        provider.access_token().await,
        Err(CliError::Auth(_))
    ));
    assert_eq!(server.received_requests().await.unwrap().len(), 0);
}

#[tokio::test]
async fn refresh_lock_file_is_created_and_does_not_block_a_single_process() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "access_token": "access", "expires_in": 3600, "refresh_token": "next",
        })))
        .mount(&server)
        .await;

    let dir = tempfile::tempdir().unwrap();
    let lock_path = dir.path().join("locks").join("prod.refresh.lock");
    let provider = AuthCodeProvider::new(
        reqwest::Client::new(),
        "prod".into(),
        format!("{}/connect/token", server.uri()),
        "client-123".into(),
        store_with_refresh_token(Some("first")),
        Some(lock_path.clone()),
    );
    assert_eq!(provider.access_token().await.unwrap(), "access");
    assert!(lock_path.exists());
}

#[tokio::test]
async fn login_flow_catches_the_loopback_redirect_and_exchanges_the_code() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .and(header("authorization", BASIC_AUTH))
        .and(body_string_contains("grant_type=authorization_code"))
        .and(body_string_contains("code=the-code"))
        .and(body_string_contains(
            "redirect_uri=http%3A%2F%2F127.0.0.1%3A",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "access_token": "first-access",
            "expires_in": 3600,
            "refresh_token": "first-refresh",
        })))
        .expect(1)
        .mount(&server)
        .await;

    let free_port = std::net::TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let redirect_uri = format!("http://127.0.0.1:{free_port}/callback");
    let authorize_url = format!("{}/connect/authorize", server.uri());
    let token_url = format!("{}/connect/token", server.uri());

    // Stands in for the browser: reads the state out of the authorize URL and "lands" on the
    // redirect URI with a code, retrying until the CLI's listener is up.
    let act_as_browser = |opened_url: &str| {
        let opened = url::Url::parse(opened_url).unwrap();
        let params: std::collections::HashMap<String, String> =
            opened.query_pairs().into_owned().collect();
        assert_eq!(params["client_id"], "client-123");
        assert_eq!(params["scope"], "openid offline_access");
        let landing_url = format!(
            "{}?code=the-code&state={}",
            params["redirect_uri"], params["state"]
        );
        tokio::spawn(async move {
            for _ in 0..100 {
                if reqwest::get(&landing_url).await.is_ok() {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        });
    };

    let token = run_login_flow(
        &reqwest::Client::new(),
        &LoginRequest {
            authorize_url: &authorize_url,
            token_url: &token_url,
            client_id: "client-123",
            client_secret: "s3cret",
            redirect_uri: &redirect_uri,
            scopes: "openid offline_access",
            relay_port: DEFAULT_PORT,
            paste: false,
        },
        act_as_browser,
    )
    .await
    .unwrap();
    assert_eq!(token.access_token, "first-access");
    assert_eq!(token.refresh_token.as_deref(), Some("first-refresh"));
}

#[tokio::test]
async fn login_without_a_refresh_token_is_rejected_with_the_scope_hint() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "access_token": "access-only", "expires_in": 3600,
        })))
        .mount(&server)
        .await;

    let free_port = std::net::TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let redirect_uri = format!("http://127.0.0.1:{free_port}/callback");
    let authorize_url = format!("{}/connect/authorize", server.uri());
    let token_url = format!("{}/connect/token", server.uri());
    let act_as_browser = |opened_url: &str| {
        let opened = url::Url::parse(opened_url).unwrap();
        let state = opened
            .query_pairs()
            .find(|(key, _)| key == "state")
            .unwrap()
            .1
            .into_owned();
        let landing_url = format!("{redirect_uri}?code=c&state={state}");
        tokio::spawn(async move {
            for _ in 0..100 {
                if reqwest::get(&landing_url).await.is_ok() {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        });
    };

    let result = run_login_flow(
        &reqwest::Client::new(),
        &LoginRequest {
            authorize_url: &authorize_url,
            token_url: &token_url,
            client_id: "client-123",
            client_secret: "s3cret",
            redirect_uri: &redirect_uri,
            scopes: "openid",
            relay_port: DEFAULT_PORT,
            paste: false,
        },
        act_as_browser,
    )
    .await;
    let Err(CliError::Auth(message)) = result else {
        panic!("expected an auth error");
    };
    assert!(message.contains("offline_access"));
}

#[tokio::test]
async fn login_through_a_relay_page_listens_on_localhost_but_exchanges_with_the_relay_uri() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .and(body_string_contains("code=relayed-code"))
        .and(body_string_contains(
            "redirect_uri=https%3A%2F%2Frelay.example.com%2Fscriptlet.nl%3Fscript%3D1%26deploy%3D1",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "access_token": "relay-access", "expires_in": 3600, "refresh_token": "relay-refresh",
        })))
        .expect(1)
        .mount(&server)
        .await;

    let relay_port = std::net::TcpListener::bind(("127.0.0.1", 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let authorize_url = format!("{}/connect/authorize", server.uri());
    let token_url = format!("{}/connect/token", server.uri());

    // Stands in for the browser and the relay page together: the relay page receives the
    // redirect and forwards the same query string to the CLI's localhost listener.
    let act_as_browser_and_relay = |opened_url: &str| {
        let opened = url::Url::parse(opened_url).unwrap();
        let params: std::collections::HashMap<String, String> =
            opened.query_pairs().into_owned().collect();
        assert_eq!(
            params["redirect_uri"],
            "https://relay.example.com/scriptlet.nl?script=1&deploy=1"
        );
        assert!(params["state"].starts_with("cli-"));
        let relayed_url = format!(
            "http://localhost:{relay_port}/callback?code=relayed-code&state={}",
            params["state"]
        );
        tokio::spawn(async move {
            let _ = reqwest::get(&relayed_url).await;
        });
    };

    let token = run_login_flow(
        &reqwest::Client::new(),
        &LoginRequest {
            authorize_url: &authorize_url,
            token_url: &token_url,
            client_id: "client-123",
            client_secret: "s3cret",
            redirect_uri: "https://relay.example.com/scriptlet.nl?script=1&deploy=1",
            scopes: "openid offline_access",
            relay_port,
            paste: false,
        },
        act_as_browser_and_relay,
    )
    .await
    .unwrap();
    assert_eq!(token.refresh_token.as_deref(), Some("relay-refresh"));
}

#[tokio::test]
async fn token_endpoint_outage_is_a_network_error_not_rejected_credentials() {
    for outage_status in [429, 503] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/connect/token"))
            .respond_with(ResponseTemplate::new(outage_status).set_body_string("try later"))
            .mount(&server)
            .await;

        let provider = provider_for(&server, store_with_refresh_token(Some("still-good")));
        let Err(CliError::Network(message)) = provider.access_token().await else {
            panic!("expected a network error for {outage_status}");
        };
        assert!(message.contains("unavailable"));
        assert!(!message.contains("account add"));
    }
}

#[tokio::test]
async fn rejected_token_is_refreshed_even_when_the_cached_copy_cannot_be_deleted() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "access_token": "replacement", "expires_in": 3600, "refresh_token": "next",
        })))
        .expect(1)
        .mount(&server)
        .await;

    let store = store_with_refresh_token(Some("first"));
    store
        .set_token(
            "prod",
            &CachedToken {
                access_token: "rejected-by-the-gateway".into(),
                expires_at_epoch: now_epoch() + 3600,
            },
        )
        .unwrap();
    store
        .fail_deletes
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let provider = provider_for(&server, store.clone());

    assert_eq!(
        provider.access_token().await.unwrap(),
        "rejected-by-the-gateway"
    );
    provider.invalidate();
    assert_eq!(provider.access_token().await.unwrap(), "replacement");
    // back to the cache afterwards: the mock's expect(1) fails the test on a second refresh
    assert_eq!(provider.access_token().await.unwrap(), "replacement");
}

#[tokio::test]
async fn token_another_process_stored_after_a_rejection_is_reused_without_refreshing() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "access_token": "should-not-be-requested", "expires_in": 3600, "refresh_token": "x",
        })))
        .expect(0)
        .mount(&server)
        .await;

    let store = store_with_refresh_token(Some("first"));
    let cache = |access_token: &str| {
        store
            .set_token(
                "prod",
                &CachedToken {
                    access_token: access_token.into(),
                    expires_at_epoch: now_epoch() + 3600,
                },
            )
            .unwrap();
    };
    cache("rejected-by-the-gateway");
    let provider = provider_for(&server, store.clone());
    assert_eq!(
        provider.access_token().await.unwrap(),
        "rejected-by-the-gateway"
    );

    provider.invalidate();
    // another CLI process refreshed while this one was waiting for the lock
    cache("stored-by-another-process");

    assert_eq!(
        provider.access_token().await.unwrap(),
        "stored-by-another-process"
    );
}
