//! P6.2 module 4 (ui-admin) — additive canonical wire + never-leak contracts.
//!
//! Cross-checks FM-013/014/015 UI-admin JSON surfaces against the source of
//! truth (`src/network/api/{users,topology}.rs`). Existing
//! `admin_ui_api_contracts.rs`, `sso_*`, `tenant_*` and
//! `ui_components_integration.rs` suites stay untouched; this file only adds
//! regression alarms. No GSV code copied.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use axum::Router;
use poolai::core::state::ApiContext;
use poolai::network::api::create_api_routes;
use serde_json::Value;
use tower::ServiceExt;

const FORBIDDEN_KEYS: &[&str] = &[
    "password",
    "password_hash",
    "passwd",
    "secret",
    "api_key",
    "private_key",
    "token",
];

fn assert_no_secret_keys(value: &Value, path: &str) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let lower = key.to_ascii_lowercase();
                assert!(
                    !FORBIDDEN_KEYS
                        .iter()
                        .any(|forbidden| lower.contains(forbidden)),
                    "{path}: admin wire must never expose `{key}`"
                );
                assert_no_secret_keys(child, &format!("{path}.{key}"));
            }
        }
        Value::Array(items) => {
            for (i, child) in items.iter().enumerate() {
                assert_no_secret_keys(child, &format!("{path}[{i}]"));
            }
        }
        _ => {}
    }
}

async fn get_json(path: &str) -> (StatusCode, Value) {
    let app = Router::new()
        .nest("/api/v1", create_api_routes())
        .with_state(ApiContext::default());
    let resp = app
        .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let value: Value = serde_json::from_slice(&bytes).expect("admin JSON body");
    (status, value)
}

/// FM-014: `GET /users` returns `UserInfo` (never a password hash) or a
/// structured 503 when the user manager is not initialized.
#[tokio::test]
async fn p62_ui_admin_users_are_shape_stable_and_never_leak_secrets() {
    let (status, body) = get_json("/api/v1/users").await;
    assert_no_secret_keys(&body, "P62-UIADM-01");

    if status == StatusCode::OK {
        let users = body.as_array().expect("200 users must be a JSON array");
        for user in users {
            for key in [
                "id",
                "username",
                "role",
                "active",
                "created_at",
                "updated_at",
            ] {
                assert!(
                    user.get(key).is_some(),
                    "P62-UIADM-01: UserInfo missing `{key}`: {user:?}"
                );
            }
        }
    } else {
        assert_eq!(
            status,
            StatusCode::SERVICE_UNAVAILABLE,
            "P62-UIADM-01: unexpected status {status}: {body}"
        );
        assert!(
            body.get("error").is_some(),
            "P62-UIADM-01: structured error expected: {body}"
        );
    }
}

/// FM-014: `GET /topology/nodes` returns `{ nodes: { id: NodeResources } }` or
/// a structured subsystem-unavailable error.
#[tokio::test]
async fn p62_ui_admin_topology_nodes_are_shape_stable() {
    let (status, body) = get_json("/api/v1/topology/nodes").await;
    assert_no_secret_keys(&body, "P62-UIADM-02");

    if status == StatusCode::OK {
        let nodes = body
            .get("nodes")
            .and_then(Value::as_object)
            .expect("200 topology nodes must carry a `nodes` object");
        for (id, node) in nodes {
            for key in [
                "node_id",
                "available_gpu_memory_mb",
                "total_gpu_memory_mb",
                "available_cpu_cores",
                "total_cpu_cores",
                "available_memory_mb",
                "total_memory_mb",
                "current_load",
            ] {
                assert!(
                    node.get(key).is_some(),
                    "P62-UIADM-02: node `{id}` missing `{key}`: {node:?}"
                );
            }
        }
    } else {
        assert_eq!(
            status,
            StatusCode::SERVICE_UNAVAILABLE,
            "P62-UIADM-02: unexpected status {status}: {body}"
        );
        assert!(
            body.get("error").is_some(),
            "P62-UIADM-02: structured error expected: {body}"
        );
    }
}
