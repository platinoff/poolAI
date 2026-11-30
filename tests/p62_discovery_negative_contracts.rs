//! P6.2 module 3 (discovery) — additive canonical negative contracts.
//!
//! Table-driven checks that the two peer-facing POST endpoints reject an
//! empty `peer_id` before touching discovery state. Existing `discovery_*`
//! suites stay 1:1; this file only adds regression alarms. No GSV code copied.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use axum::Router;
use poolai::core::state::ApiContext;
use poolai::network::api::discovery::create_discovery_routes;
use serde_json::{json, Value};
use tower::ServiceExt;

#[derive(Clone, Copy, Debug)]
struct Case {
    id: &'static str,
    path: &'static str,
    op: &'static str,
}

const CASES: &[Case] = &[
    Case {
        id: "P62-DISC-01",
        path: "/api/v1/discovery/register-remote",
        op: "register_remote",
    },
    Case {
        id: "P62-DISC-02",
        path: "/api/v1/discovery/heartbeat-remote",
        op: "heartbeat_remote",
    },
];

async fn app() -> Router {
    Router::new()
        .nest("/api/v1", create_discovery_routes())
        .with_state(ApiContext::default())
}

#[tokio::test]
async fn p62_discovery_rejects_empty_peer_id() {
    for case in CASES {
        let app = app().await;
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(case.path)
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::to_vec(&json!({
                            "peer_id": "   ",
                            "address": "127.0.0.1",
                            "port": 18_081,
                        }))
                        .unwrap(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            resp.status(),
            StatusCode::BAD_REQUEST,
            "{}: empty peer_id must be rejected",
            case.id
        );
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let v: Value = serde_json::from_slice(&bytes).expect("json body");
        let text = v.to_string();
        assert!(
            text.contains(case.op) || text.contains("peer_id"),
            "{}: error should name the operation or field: {text}",
            case.id
        );
    }
}
