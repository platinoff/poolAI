//! Security band 2026-12-18: `/raft/*` shared-secret auth
//! (`POOLAI_RAFT_SECRET` / header `x-poolai-raft-secret`).
//!
//! Run: `cargo test -j 1 --features raft,test-utils --test raft_auth_integration -- --test-threads=1`

#![cfg(feature = "raft")]

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use poolai::network::api::raft_rpc::create_raft_rpc_routes_with_secret;
use poolai::raid::raft::{RaftConfig, RaidRaftNode};
use poolai::raid::raft_transport::RAFT_SECRET_HEADER;
use poolai::raid::{RaidConfig, RaidManager, RaidMode};
use std::sync::Arc;
use tempfile::TempDir;
use tower::ServiceExt;

async fn build_node(temp: &TempDir) -> Arc<RaidRaftNode> {
    let raid_manager = Arc::new(RaidManager::new(RaidConfig {
        mode: RaidMode::Local,
        base_path: temp.path().join("raid-data"),
        quota_bytes: None,
        retention_days: None,
        gc_on_startup: false,
    }));
    raid_manager.initialize().await.unwrap();
    let node = RaidRaftNode::new(
        RaftConfig {
            node_id: 1,
            cluster_members: vec![1],
            election_timeout: 1000,
            heartbeat_interval: 100,
        },
        raid_manager,
        temp.path().join("raft-node"),
    )
    .unwrap();
    Arc::new(node)
}

async fn post_vote(app: Router, secret: Option<&str>) -> StatusCode {
    let mut builder = Request::builder().method("POST").uri("/raft/vote");
    if let Some(secret) = secret {
        builder = builder.header(RAFT_SECRET_HEADER, secret);
    }
    app.oneshot(builder.body(Body::empty()).unwrap())
        .await
        .unwrap()
        .status()
}

#[tokio::test]
async fn raft_rpc_requires_secret_when_configured() {
    let temp = TempDir::new().unwrap();
    let node = build_node(&temp).await;
    let app =
        || create_raft_rpc_routes_with_secret::<()>(node.clone(), Some("cluster-secret".into()));

    assert_eq!(post_vote(app(), None).await, StatusCode::UNAUTHORIZED);
    assert_eq!(
        post_vote(app(), Some("wrong-secret")).await,
        StatusCode::UNAUTHORIZED
    );
    // Correct secret passes the gate (empty body then fails JSON extraction,
    // which is fine — the point is it is not 401/404).
    let status = post_vote(app(), Some("cluster-secret")).await;
    assert_ne!(status, StatusCode::UNAUTHORIZED);
    assert_ne!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn raft_rpc_open_when_no_secret_configured_dev_compat() {
    let temp = TempDir::new().unwrap();
    let node = build_node(&temp).await;
    let app = create_raft_rpc_routes_with_secret::<()>(node, None);
    let status = post_vote(app, None).await;
    assert_ne!(status, StatusCode::UNAUTHORIZED);
    assert_ne!(status, StatusCode::NOT_FOUND);
}
