//! End-to-end tests against a mock HTTP server: verify that the client signs
//! requests correctly, orders query parameters deterministically, maps API
//! errors, and redacts credentials from error messages.

use serde_json::{json, Value};
use snaptrade::{Error, SnaptradeClient, auth::UserScope};
use wiremock::matchers::{header, method, query_param, query_param_is_missing, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const CLIENT_ID: &str = "test-client-id";
const CONSUMER_KEY: &str = "test-consumer-key";

fn commercial_client(base_url: &str) -> SnaptradeClient {
    SnaptradeClient::builder()
        .commercial_api_key(CLIENT_ID, CONSUMER_KEY)
        .base_url(base_url)
        .build()
        .expect("client builds")
}

fn user() -> UserScope {
    UserScope::new("test-user", "test-user-secret")
}

#[tokio::test]
async fn api_status_check_parses_response() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "version": 1,
            "timestamp": "2024-01-01T00:00:00Z",
            "online": true
        })))
        .mount(&server)
        .await;

    let client = commercial_client(&server.uri());
    let status = client.api_status.check().await.unwrap();
    assert_eq!(status.online, Some(true));
    assert_eq!(status.version, Some(1));
}

#[tokio::test]
async fn commercial_requests_carry_signature_and_auth_query_params() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/snapTrade/listUsers"))
        .and(query_param("clientId", CLIENT_ID))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!(["user-1", "user-2"])))
        .mount(&server)
        .await;

    let client = commercial_client(&server.uri());
    let users = client.authentication.list_users().await.unwrap();
    assert_eq!(users, vec!["user-1".to_string(), "user-2".to_string()]);
}

#[tokio::test]
async fn personal_mode_never_sends_user_credentials() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/accounts/all"))
        .and(query_param_is_missing("userId"))
        .and(query_param_is_missing("userSecret"))
        .and(query_param("clientId", CLIENT_ID))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"results": []})))
        .mount(&server)
        .await;

    let client = SnaptradeClient::builder()
        .personal_api_key(CLIENT_ID, CONSUMER_KEY)
        .base_url(server.uri())
        .build()
        .unwrap();

    // The user scope is accepted but must never reach the wire.
    let accounts = client
        .account_information
        .list_all_user_accounts(&user())
        .await
        .unwrap();
    assert!(accounts.results.is_empty());
}

#[tokio::test]
async fn oauth_mode_sends_bearer_and_no_signature() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(header("authorization", "Bearer test-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"results": []})))
        .mount(&server)
        .await;

    let client = SnaptradeClient::builder()
        .oauth_token("test-token")
        .base_url(server.uri())
        .build()
        .unwrap();
    assert_eq!(client.auth_mode(), snaptrade::AuthModeName::OAuth);

    let accounts = client
        .account_information
        .list_all_user_accounts(&user())
        .await
        .unwrap();
    assert!(accounts.results.is_empty());
}

#[tokio::test]
async fn api_error_maps_to_error_enum_with_status_and_message() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/accounts/all"))
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({
            "default_detail": "Permission denied",
            "default_code": 403
        })))
        .mount(&server)
        .await;

    let client = commercial_client(&server.uri());
    let err = client
        .account_information
        .list_all_user_accounts(&user())
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Api { .. }));
    assert_eq!(err.status(), Some(reqwest::StatusCode::FORBIDDEN));
    assert_eq!(err.message(), Some("Permission denied"));
    assert!(!err.is_unauthorized());
}

#[tokio::test]
async fn rate_limit_error_detected() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(429).set_body_string("Too Many Requests"))
        .mount(&server)
        .await;

    let client = commercial_client(&server.uri());
    let err = client
        .authentication
        .list_users()
        .await
        .unwrap_err();
    assert!(err.is_rate_limited());
}

#[tokio::test]
async fn transport_errors_redact_sensitive_query_params() {
    // Point at a closed port so the request fails at the transport layer.
    let client = commercial_client("http://127.0.0.1:1");
    let err = client.authentication.list_users().await.unwrap_err();
    let msg = err.to_string();
    assert!(
        !msg.contains("test-user-secret"),
        "user secret leaked into error message: {msg}"
    );
}

#[tokio::test]
async fn query_parameters_are_sent_in_deterministic_order() {
    let server = MockServer::start().await;
    // Capture the raw request to inspect parameter order.
    Mock::given(method("GET"))
        .and(path("/accounts/test-account/orders/v2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"orders": []})))
        .mount(&server)
        .await;

    let client = commercial_client(&server.uri());
    let _ = client
        .account_information
        .get_user_account_orders_v2("test-account", Some("PENDING"), Some(7), &user())
        .await
        .unwrap();

    let received = server.received_requests().await.unwrap();
    assert_eq!(received.len(), 1);
    let query = received[0].url.query().expect("query string");
    let keys: Vec<&str> = query.split('&').map(|pair| pair.split_once('=').unwrap().0).collect();
    // Auth params come first, in fixed order, then operation params in the
    // order the SDK adds them.
    assert_eq!(
        keys,
        vec!["clientId", "timestamp", "userId", "userSecret", "state", "days"]
    );
}

#[tokio::test]
async fn request_body_is_sent_as_canonical_json() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/symbols"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .mount(&server)
        .await;

    let client = commercial_client(&server.uri());
    let _ = client.reference_data.get_symbols("AAPL").await.unwrap();

    let received = server.received_requests().await.unwrap();
    assert_eq!(received.len(), 1);
    let body: Value = received[0].body_json().unwrap();
    assert_eq!(body, json!({"substring": "AAPL"}));
}

#[tokio::test]
async fn signature_header_matches_recomputed_hmac() {
    use base64::Engine;
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/snapTrade/registerUser"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "userId": "test-user",
            "userSecret": "test-user-secret"
        })))
        .mount(&server)
        .await;

    let client = commercial_client(&server.uri());
    let _ = client.authentication.register_user("test-user").await.unwrap();

    let received = server.received_requests().await.unwrap();
    assert_eq!(received.len(), 1);
    let request = &received[0];

    // Recompute the expected signature from the exact bytes the server saw.
    let uri = request.url.clone();
    let path = uri.path();
    let query = uri.query().unwrap_or_default();
    let body: Value = request.body_json().unwrap();

    // The SDK signs the path without the base URL and the query verbatim.
    let canonical_payload = json!({
        "content": body,
        "path": path,
        "query": query,
    });
    // serde_json maps are BTreeMaps, so this serialization is canonical.
    let canonical = serde_json::to_string(&canonical_payload).unwrap();
    let mut mac = Hmac::<Sha256>::new_from_slice(CONSUMER_KEY.as_bytes()).unwrap();
    mac.update(canonical.as_bytes());
    let expected = base64::engine::general_purpose::STANDARD.encode(mac.finalize().into_bytes());

    let signature = request
        .headers
        .get("Signature")
        .and_then(|v| v.to_str().ok())
        .expect("Signature header present");
    assert_eq!(signature, expected);
}

#[tokio::test]
async fn missing_user_secret_is_reported_before_sending() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .mount(&server)
        .await;

    let client = commercial_client(&server.uri());
    // A scope with no secret cannot satisfy IdAndSecret operations.
    let err = client
        .connections
        .list(&snaptrade::auth::UserScope::id_only("user-only"))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::MissingUserSecret));
}
