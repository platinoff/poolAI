//! Inbound Raft RPC over HTTP (`/raft/*`). Used by `HttpRaftTransport` and PH-S06 harness.
//!
//! Auth (security band 2026-12-18): when `POOLAI_RAFT_SECRET` is set, every
//! `/raft/*` request must carry header `x-poolai-raft-secret` with the same
//! value (constant-time compare, `401` otherwise) — mirroring the Telegram
//! webhook-secret precedent. Unset keeps the dev/trusted-LAN behaviour so
//! existing harnesses and owner scenarios do not break; server startup logs
//! a loud warning in that case (see `network::start_server`).

#[cfg(feature = "raft")]
use crate::core::error::AppError;
#[cfg(feature = "raft")]
use crate::core::user_manager::constant_time_eq;
#[cfg(feature = "raft")]
use crate::raid::raft::{RaidRaftNode, RaidRaftOperation};
#[cfg(feature = "raft")]
use crate::raid::raft_transport::{raft_secret_from_env, RAFT_SECRET_HEADER};
#[cfg(feature = "raft")]
use async_raft::raft::{
    AppendEntriesRequest, AppendEntriesResponse, InstallSnapshotRequest, InstallSnapshotResponse,
    VoteRequest, VoteResponse,
};
#[cfg(feature = "raft")]
use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
#[cfg(feature = "raft")]
use std::sync::Arc;

#[cfg(feature = "raft")]
async fn raft_append_entries_handler(
    State(node): State<Arc<RaidRaftNode>>,
    Json(rpc): Json<AppendEntriesRequest<RaidRaftOperation>>,
) -> Result<Json<AppendEntriesResponse>, AppError> {
    let resp = node.handle_append_entries(rpc).await?;
    Ok(Json(resp))
}

#[cfg(feature = "raft")]
async fn raft_vote_handler(
    State(node): State<Arc<RaidRaftNode>>,
    Json(rpc): Json<VoteRequest>,
) -> Result<Json<VoteResponse>, AppError> {
    let resp = node.handle_vote(rpc).await?;
    Ok(Json(resp))
}

#[cfg(feature = "raft")]
async fn raft_install_snapshot_handler(
    State(node): State<Arc<RaidRaftNode>>,
    Json(rpc): Json<InstallSnapshotRequest>,
) -> Result<Json<InstallSnapshotResponse>, AppError> {
    let resp = node.handle_install_snapshot(rpc).await?;
    Ok(Json(resp))
}

/// Shared-secret gate for `/raft/*`. `None` secret = open (dev/trusted LAN,
/// warned at startup); `Some` = header must match in constant time.
#[cfg(feature = "raft")]
async fn raft_secret_middleware(secret: Option<Arc<str>>, req: Request, next: Next) -> Response {
    if let Some(expected) = secret.as_deref() {
        let presented = req
            .headers()
            .get(RAFT_SECRET_HEADER)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if !constant_time_eq(presented.as_bytes(), expected.as_bytes()) {
            return (StatusCode::UNAUTHORIZED, "raft secret required").into_response();
        }
    }
    next.run(req).await
}

/// Routes expected by [`crate::raid::raft_transport::HttpRaftTransport`],
/// with the shared secret read from `POOLAI_RAFT_SECRET` at route creation.
///
/// Generic over the outer router state so it can be merged into
/// `Router<ApiContext>` at the server or served standalone as `Router<()>`.
#[cfg(feature = "raft")]
pub fn create_raft_rpc_routes<S>(node: Arc<RaidRaftNode>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    create_raft_rpc_routes_with_secret(node, raft_secret_from_env())
}

/// [`create_raft_rpc_routes`] with an explicit secret (tests / embedding;
/// avoids process-env mutation).
#[cfg(feature = "raft")]
pub fn create_raft_rpc_routes_with_secret<S>(
    node: Arc<RaidRaftNode>,
    secret: Option<String>,
) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let secret: Option<Arc<str>> = secret
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(Arc::from);
    Router::new()
        .route("/raft/append-entries", post(raft_append_entries_handler))
        .route("/raft/vote", post(raft_vote_handler))
        .route(
            "/raft/install-snapshot",
            post(raft_install_snapshot_handler),
        )
        .layer(middleware::from_fn(move |req, next| {
            raft_secret_middleware(secret.clone(), req, next)
        }))
        .with_state(node)
}
