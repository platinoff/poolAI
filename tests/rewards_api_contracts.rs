//! UIX-8.4 rewards write API contracts (`POST /api/v1/rewards`).
//!
//! Write requires `write:all` (admin); operator/viewer/anonymous are rejected.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use axum::Router;
use poolai::core::state::ApiContext;
use poolai::network::api::create_api_routes;
use poolai::network::auth::{generate_token, UserRole};
use serde_json::{json, Value};
use tower::ServiceExt;

fn rewards_app() -> Router {
    Router::new()
        .nest("/api/v1", create_api_routes())
        .with_state(ApiContext::default())
}

fn token_for(role: UserRole) -> String {
    generate_token("rewards-contract-user", role).expect("token")
}

fn unique_user(tag: &str) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("uix84-{tag}-{nanos}")
}

async fn request_json(
    app: &Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
    auth: Option<&str>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = auth {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let req_body = if let Some(v) = body {
        builder = builder.header("content-type", "application/json");
        Body::from(serde_json::to_vec(&v).unwrap())
    } else {
        Body::empty()
    };
    let response = app
        .clone()
        .oneshot(builder.body(req_body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let v: Value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&bytes) }))
    };
    (status, v)
}

fn reward_payload(user: &str) -> Value {
    json!({
        "user_id": user,
        "reward_type": "Performance",
        "level": "Gold",
        "base_amount": 100.0,
        "description": "UIX-8.4 contract reward"
    })
}

#[tokio::test]
async fn rewards_write_without_token_returns_401() {
    let app = rewards_app();
    let (status, v) = request_json(
        &app,
        "POST",
        "/api/v1/rewards",
        Some(reward_payload("uix84-anon")),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{v:?}");
    assert!(v.get("error").is_some(), "structured error: {v:?}");
}

#[tokio::test]
async fn rewards_write_operator_returns_403() {
    let app = rewards_app();
    let operator = token_for(UserRole::Operator);
    let (status, v) = request_json(
        &app,
        "POST",
        "/api/v1/rewards",
        Some(reward_payload("uix84-operator")),
        Some(&operator),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{v:?}");
    assert!(v.get("error").is_some(), "structured error: {v:?}");
}

#[tokio::test]
async fn rewards_write_admin_creates_and_lists() {
    let app = rewards_app();
    let admin = token_for(UserRole::Admin);
    let user = unique_user("admin");

    let (status, created) = request_json(
        &app,
        "POST",
        "/api/v1/rewards",
        Some(reward_payload(&user)),
        Some(&admin),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created:?}");
    let id = created
        .get("id")
        .and_then(|v| v.as_str())
        .expect("reward id")
        .to_string();
    // Performance 1.5 x Gold 3 x 100 = 450
    assert_eq!(created.get("amount").and_then(|v| v.as_f64()), Some(450.0));

    let (list_status, list) =
        request_json(&app, "GET", &format!("/api/v1/rewards/{user}"), None, None).await;
    assert_eq!(list_status, StatusCode::OK);
    assert!(
        list.as_array().is_some_and(|rows| rows
            .iter()
            .any(|r| r.get("id").and_then(|v| v.as_str()) == Some(id.as_str()))),
        "created reward must be listed: {list:?}"
    );

    let (progress_status, progress) = request_json(
        &app,
        "GET",
        &format!("/api/v1/rewards/progress/{user}"),
        None,
        None,
    )
    .await;
    assert_eq!(progress_status, StatusCode::OK);
    assert!(
        progress
            .get("total_rewards")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0)
            >= 450.0
    );
}

#[tokio::test]
async fn rewards_write_invalid_payload_returns_400() {
    let app = rewards_app();
    let admin = token_for(UserRole::Admin);

    let mut negative = reward_payload("uix84-negative");
    negative["base_amount"] = json!(-1.0);
    let (neg_status, neg_body) = request_json(
        &app,
        "POST",
        "/api/v1/rewards",
        Some(negative),
        Some(&admin),
    )
    .await;
    assert_eq!(neg_status, StatusCode::BAD_REQUEST, "{neg_body:?}");

    let mut empty_user = reward_payload(" ");
    empty_user["user_id"] = json!("  ");
    let (empty_status, empty_body) = request_json(
        &app,
        "POST",
        "/api/v1/rewards",
        Some(empty_user),
        Some(&admin),
    )
    .await;
    assert_eq!(empty_status, StatusCode::BAD_REQUEST, "{empty_body:?}");
}
