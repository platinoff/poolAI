//! Worker management API endpoints
//!
//! Provides endpoints for managing workers in the pool:
//! - List workers
//! - Create worker
//! - Delete worker

use axum::{
    extract::{Json, Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
    Json as AxumJson, Router,
};
use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, ErrorContext};
use crate::core::state::ApiContext;
use crate::network::api::common::HttpAppError;
use crate::network::auth::auth_middleware;
use crate::network::validation;
use crate::services::worker_pool_service::{
    AddWorkerError, CreateWorkerInput, RemoveWorkerError, WorkerPoolService,
};

/// Re-export for callers that imported `WorkerInfo` from this module.
pub use crate::services::worker_pool_service::WorkerInfo;

#[derive(Deserialize)]
pub struct CreateWorkerRequest {
    worker_id: String,
    max_concurrent_requests: Option<usize>,
    request_timeout_ms: Option<u64>,
    health_check_interval_ms: Option<u64>,
    enable_caching: Option<bool>,
    cache_size: Option<usize>,
    max_memory_mb: Option<usize>,
    cpu_priority: Option<u8>,
    gpu_device: Option<usize>,
    auto_restart: Option<bool>,
    resource_monitoring: Option<bool>,
}

#[derive(Serialize)]
struct CreateWorkerResponse {
    worker_id: String,
    message: String,
}

#[derive(Serialize)]
struct DeleteWorkerResponse {
    worker_id: String,
    message: String,
}

/// Create worker management routes
pub fn create_workers_routes() -> Router<ApiContext> {
    Router::new()
        .route("/workers", get(workers_handler))
        .route(
            "/workers",
            post(worker_create_handler).layer(axum::middleware::from_fn(auth_middleware)),
        )
        .route(
            "/workers/{id}",
            delete(worker_delete_handler).layer(axum::middleware::from_fn(auth_middleware)),
        )
}

async fn workers_handler(
    State(ctx): State<ApiContext>,
) -> Result<AxumJson<Vec<WorkerInfo>>, AppError> {
    Ok(AxumJson(WorkerPoolService::list_workers(&ctx).await))
}

/// Shared create path for the axum handler and the Topcoat procedure.
///
/// Keeps the handler's validation, defaults and error mapping identical and
/// returns the created worker id.
pub async fn create_worker_inner(
    ctx: &ApiContext,
    payload: CreateWorkerRequest,
) -> Result<String, HttpAppError> {
    if let Err(e) = validation::validate_worker_id(&payload.worker_id) {
        return Err(
            HttpAppError::new(AppError::ValidationError(e.to_string())).with_context(
                ErrorContext::new("create_worker").with_resource("worker_id", &payload.worker_id),
            ),
        );
    }

    let max_concurrent_requests = payload.max_concurrent_requests.unwrap_or(10);
    let request_timeout_ms = payload.request_timeout_ms.unwrap_or(5000);
    let health_check_interval_ms = payload.health_check_interval_ms.unwrap_or(1000);
    let cache_size = payload.cache_size.unwrap_or(1000);
    let max_memory_mb = payload.max_memory_mb.unwrap_or(2048);
    let cpu_priority = payload.cpu_priority.unwrap_or(5);

    if let Err(e) = validation::validate_worker_config(
        max_concurrent_requests,
        request_timeout_ms,
        health_check_interval_ms,
        cache_size,
        max_memory_mb,
        cpu_priority,
    ) {
        return Err(
            HttpAppError::new(AppError::ValidationError(e.to_string())).with_context(
                ErrorContext::new("create_worker").with_resource("worker_id", &payload.worker_id),
            ),
        );
    }

    let input = CreateWorkerInput {
        worker_id: payload.worker_id.clone(),
        max_concurrent_requests,
        request_timeout_ms,
        health_check_interval_ms,
        enable_caching: payload.enable_caching.unwrap_or(true),
        cache_size,
        max_memory_mb,
        cpu_priority,
        gpu_device: payload.gpu_device,
        auto_restart: payload.auto_restart.unwrap_or(true),
        resource_monitoring: payload.resource_monitoring.unwrap_or(true),
    };

    match WorkerPoolService::add_worker(ctx, input).await {
        Ok(()) => Ok(payload.worker_id),
        Err(AddWorkerError::PoolNotReady) => {
            Err(HttpAppError::new(AppError::SubsystemUnavailable(
                "Pool not initialized; worker pool manager is not available".to_string(),
            ))
            .with_context(ErrorContext::new("create_worker").with_resource("pool", "default")))
        }
        Err(AddWorkerError::Operation(e)) => {
            Err(HttpAppError::new(AppError::InternalError(format!(
                "Failed to create worker: {} (worker_id='{}')",
                e, payload.worker_id
            )))
            .with_context(
                ErrorContext::new("create_worker").with_resource("worker_id", &payload.worker_id),
            ))
        }
    }
}

/// Shared create path from a JSON payload (Topcoat procedure args are strings).
pub async fn create_worker_from_json(
    ctx: &ApiContext,
    payload_json: &str,
) -> Result<String, HttpAppError> {
    let payload: CreateWorkerRequest = serde_json::from_str(payload_json).map_err(|e| {
        HttpAppError::new(AppError::ValidationError(format!(
            "invalid worker payload: {e}"
        )))
    })?;
    create_worker_inner(ctx, payload).await
}

async fn worker_create_handler(
    State(ctx): State<ApiContext>,
    Json(payload): Json<CreateWorkerRequest>,
) -> impl IntoResponse {
    match create_worker_inner(&ctx, payload).await {
        Ok(worker_id) => {
            let response = CreateWorkerResponse {
                worker_id,
                message: "Worker created successfully".to_string(),
            };
            (StatusCode::CREATED, AxumJson(response)).into_response()
        }
        Err(e) => e.into_response(),
    }
}

/// Shared delete path for the axum handler and the Topcoat procedure.
pub async fn delete_worker_inner(ctx: &ApiContext, worker_id: &str) -> Result<(), HttpAppError> {
    match WorkerPoolService::remove_worker(ctx, worker_id).await {
        Ok(()) => Ok(()),
        Err(RemoveWorkerError::PoolNotReady) => {
            Err(HttpAppError::new(AppError::SubsystemUnavailable(
                "Pool not initialized; worker pool manager is not available".to_string(),
            ))
            .with_context(ErrorContext::new("delete_worker").with_resource("pool", "default")))
        }
        Err(RemoveWorkerError::Operation(e)) => Err(HttpAppError::new(AppError::ApiNotFound(
            format!("Failed to delete worker: {} (worker_id='{}')", e, worker_id),
        ))
        .with_context(ErrorContext::new("delete_worker").with_resource("worker_id", worker_id))),
    }
}

async fn worker_delete_handler(
    State(ctx): State<ApiContext>,
    Path(worker_id): Path<String>,
) -> impl IntoResponse {
    match delete_worker_inner(&ctx, &worker_id).await {
        Ok(()) => {
            let response = DeleteWorkerResponse {
                worker_id,
                message: "Worker deleted successfully".to_string(),
            };
            AxumJson(response).into_response()
        }
        Err(e) => e.into_response(),
    }
}
