//! Jobs API (P6 / FM-020–021) — store + scheduler; `PATCH` lifecycle status updates.

use crate::core::time::UtcTimestamp;
use axum::{
    extract::{Path, State},
    handler::Handler,
    http::StatusCode,
    middleware,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};

use crate::core::error::AppError;
use crate::core::state::ApiContext;
use crate::job::{
    check_patch_lease_epoch, schedule_from_context, JobId, JobKind, JobRecord, JobResources,
    JobSpec, JobStatus, JobStore, PatchLeaseEpochError,
};
use crate::network::api::common::HttpAppError;
use crate::network::auth::{auth_middleware, RequireWriteJobs};
use crate::observability::lease_trace::{
    trace_lease_reject, LeaseOperation, LeaseOutcome, LeaseSource,
};

#[derive(Deserialize)]
struct CreateJobRequest {
    kind: JobKind,
    #[serde(default)]
    priority: u8,
    #[serde(default)]
    resources: JobResources,
    #[serde(default)]
    input_artifact_ids: Vec<String>,
    #[serde(default)]
    verification_policy: Option<String>,
    /// Galaxy §4.3.1 optional lease wire (PH-S94).
    #[serde(default)]
    lease_owner: Option<String>,
    #[serde(default)]
    lease_epoch: Option<u64>,
    #[serde(default, with = "crate::core::time::serde_rfc3339_z::option")]
    lease_expires_at: Option<UtcTimestamp>,
}

#[derive(Serialize)]
struct JobSummary {
    id: String,
    kind: JobKind,
    status: JobStatus,
    created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    worker_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    vm_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lease_owner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lease_epoch: Option<u64>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        with = "crate::core::time::serde_rfc3339_z::option"
    )]
    lease_expires_at: Option<UtcTimestamp>,
}

#[derive(Serialize)]
struct JobsListResponse {
    store_backend: &'static str,
    jobs: Vec<JobSummary>,
}

#[derive(Serialize)]
struct JobDetailResponse {
    job: JobRecord,
}

#[derive(Serialize)]
struct ScheduleJobsResponse {
    scheduled: usize,
    bound_workers: usize,
    bound_vms: usize,
    expired: usize,
}

#[derive(Deserialize)]
struct PatchJobRequest {
    status: JobStatus,
    /// Galaxy §4.3.1 CAS stub: must match active `lease_epoch` when job has lease fields (PH-S95).
    #[serde(default)]
    lease_epoch: Option<u64>,
}

#[derive(Deserialize, Default)]
struct AcquireJobLeaseRequest {
    /// Optional override; defaults to bound `worker_id` or `vm_id` (PH-S98).
    #[serde(default)]
    lease_owner: Option<String>,
}

#[derive(Deserialize)]
struct RenewJobLeaseRequest {
    lease_epoch: u64,
}

fn store() -> &'static JobStore {
    JobStore::global()
}

pub fn create_jobs_routes() -> Router<ApiContext> {
    // UIX-8.2a: jobs write operations require a bearer token with
    // `write:jobs` (operator) or `write:all` (admin); reads stay open.
    let write_auth = middleware::from_fn(auth_middleware);
    Router::new()
        .route(
            "/jobs",
            get(list_jobs).post(create_job.layer(write_auth.clone())),
        )
        .route(
            "/jobs/schedule",
            post(schedule_jobs).layer(write_auth.clone()),
        )
        .route(
            "/jobs/{id}",
            get(get_job).patch(patch_job.layer(write_auth.clone())),
        )
        .route(
            "/jobs/{id}/lease",
            post(acquire_job_lease).layer(write_auth.clone()),
        )
        .route(
            "/jobs/{id}/lease/renew",
            post(renew_job_lease).layer(write_auth),
        )
}

async fn list_jobs(State(_ctx): State<ApiContext>) -> Result<Json<JobsListResponse>, HttpAppError> {
    let jobs = store()
        .list()?
        .into_iter()
        .map(|r| JobSummary {
            id: r.spec.id.0.clone(),
            kind: r.spec.kind,
            status: r.status,
            created_at: crate::core::time::format_rfc3339(r.created_at),
            worker_id: r.worker_id,
            vm_id: r.vm_id,
            lease_owner: r.lease_owner,
            lease_epoch: r.lease_epoch,
            lease_expires_at: r.lease_expires_at,
        })
        .collect();
    Ok(Json(JobsListResponse {
        store_backend: store().store_backend_label(),
        jobs,
    }))
}

async fn create_job(
    _auth: RequireWriteJobs,
    State(ctx): State<ApiContext>,
    Json(body): Json<CreateJobRequest>,
) -> Result<(StatusCode, Json<JobSummary>), HttpAppError> {
    let summary = create_job_impl(&ctx, body).await?;
    Ok((StatusCode::CREATED, Json(summary)))
}

/// JSON-string entrypoint for the Topcoat write procedure (TC-9b).
///
/// Same validation, store and scheduler as the axum handler above; the
/// procedure owns the auth guard, this keeps one create path.
#[cfg(feature = "topcoat-ui")]
pub(crate) async fn create_job_from_json(
    ctx: &ApiContext,
    payload: &str,
) -> Result<String, HttpAppError> {
    let body: CreateJobRequest = serde_json::from_str(payload).map_err(|error| {
        HttpAppError::new(AppError::ValidationError(format!(
            "invalid job payload: {error}"
        )))
    })?;
    let summary = create_job_impl(ctx, body).await?;
    Ok(summary.id)
}

async fn create_job_impl(
    ctx: &ApiContext,
    body: CreateJobRequest,
) -> Result<JobSummary, HttpAppError> {
    let id = JobId::new(uuid::Uuid::new_v4().to_string());
    let spec = JobSpec {
        id: id.clone(),
        kind: body.kind,
        resources: body.resources,
        priority: body.priority,
        max_duration_secs: None,
        input_artifact_ids: body.input_artifact_ids,
        verification_policy: body.verification_policy,
        deadline: None,
    };
    let record = JobRecord {
        spec: spec.clone(),
        status: JobStatus::Submitted,
        created_at: crate::core::time::now(),
        worker_id: None,
        vm_id: None,
        lease_owner: body.lease_owner,
        lease_epoch: body.lease_epoch,
        lease_expires_at: body.lease_expires_at,
        migration_count: None,
        fail_reason: None,
        leased_at: None,
    };
    store().push(record)?;
    schedule_from_context(ctx, store()).await?;
    let scheduled = store()
        .get(&id.0)?
        .ok_or_else(|| AppError::InternalError("job missing after create".into()))?;
    Ok(JobSummary {
        id: id.0.clone(),
        kind: scheduled.spec.kind,
        status: scheduled.status,
        created_at: crate::core::time::format_rfc3339(scheduled.created_at),
        worker_id: scheduled.worker_id,
        vm_id: scheduled.vm_id,
        lease_owner: scheduled.lease_owner,
        lease_epoch: scheduled.lease_epoch,
        lease_expires_at: scheduled.lease_expires_at,
    })
}

async fn schedule_jobs(
    _auth: RequireWriteJobs,
    State(ctx): State<ApiContext>,
) -> Result<Json<ScheduleJobsResponse>, HttpAppError> {
    let outcome = schedule_from_context(&ctx, store()).await?;
    Ok(Json(ScheduleJobsResponse {
        scheduled: outcome.scheduled,
        bound_workers: outcome.bound_workers,
        bound_vms: outcome.bound_vms,
        expired: outcome.expired,
    }))
}

/// Entrypoint for the Topcoat write procedure (TC-9b).
///
/// Same scheduler tick as the axum handler above; the procedure owns the
/// auth guard.
#[cfg(feature = "topcoat-ui")]
pub(crate) async fn schedule_jobs_from_args(ctx: &ApiContext) -> Result<String, HttpAppError> {
    let outcome = schedule_from_context(ctx, store()).await?;
    Ok(format!(
        "scheduled={} bound_workers={} bound_vms={} expired={}",
        outcome.scheduled, outcome.bound_workers, outcome.bound_vms, outcome.expired
    ))
}

async fn get_job(
    State(_ctx): State<ApiContext>,
    Path(id): Path<String>,
) -> Result<Json<JobDetailResponse>, HttpAppError> {
    let job = store()
        .get(&id)?
        .ok_or_else(|| HttpAppError::new(AppError::ApiNotFound(format!("job '{id}' not found"))))?;
    Ok(Json(JobDetailResponse { job }))
}

async fn acquire_job_lease(
    _auth: RequireWriteJobs,
    State(_ctx): State<ApiContext>,
    Path(id): Path<String>,
    Json(body): Json<AcquireJobLeaseRequest>,
) -> Result<Json<JobDetailResponse>, HttpAppError> {
    let job = acquire_lease_impl(&id, body.lease_owner).await?;
    Ok(Json(JobDetailResponse { job }))
}

async fn acquire_lease_impl(
    id: &str,
    lease_owner: Option<String>,
) -> Result<JobRecord, HttpAppError> {
    match store().acquire_lease(id, lease_owner) {
        Ok(job) => Ok(job),
        Err(AppError::RestError {
            code: "lease_already_active",
            message,
        }) => Err(HttpAppError::new(AppError::RestError {
            code: "lease_already_active",
            message,
        })
        .with_status(StatusCode::CONFLICT)),
        Err(e) => Err(HttpAppError::new(e)),
    }
}

/// Positional entrypoint for the Topcoat write procedure (TC-9b).
#[cfg(feature = "topcoat-ui")]
pub(crate) async fn acquire_lease_from_args(
    id: String,
    lease_owner: String,
) -> Result<String, HttpAppError> {
    let owner = (!lease_owner.trim().is_empty()).then(|| lease_owner.trim().to_string());
    let job = acquire_lease_impl(&id, owner).await?;
    Ok(job.spec.id.0)
}

async fn renew_job_lease(
    _auth: RequireWriteJobs,
    State(_ctx): State<ApiContext>,
    Path(id): Path<String>,
    Json(body): Json<RenewJobLeaseRequest>,
) -> Result<Json<JobDetailResponse>, HttpAppError> {
    let job = renew_lease_impl(&id, body.lease_epoch).await?;
    Ok(Json(JobDetailResponse { job }))
}

async fn renew_lease_impl(id: &str, lease_epoch: u64) -> Result<JobRecord, HttpAppError> {
    match store().renew_lease(id, lease_epoch) {
        Ok(job) => Ok(job),
        Err(AppError::RestError {
            code: "lease_epoch_rejected",
            message,
        }) => Err(HttpAppError::new(AppError::RestError {
            code: "lease_epoch_rejected",
            message,
        })
        .with_status(StatusCode::CONFLICT)),
        Err(AppError::RestError {
            code: "lease_expired",
            message,
        }) => Err(HttpAppError::new(AppError::RestError {
            code: "lease_expired",
            message,
        })
        .with_status(StatusCode::CONFLICT)),
        Err(e) => Err(HttpAppError::new(e)),
    }
}

/// Positional entrypoint for the Topcoat write procedure (TC-9b).
#[cfg(feature = "topcoat-ui")]
pub(crate) async fn renew_lease_from_args(
    id: String,
    lease_epoch: u64,
) -> Result<String, HttpAppError> {
    let job = renew_lease_impl(&id, lease_epoch).await?;
    Ok(job.spec.id.0)
}

async fn patch_job(
    _auth: RequireWriteJobs,
    State(_ctx): State<ApiContext>,
    Path(id): Path<String>,
    Json(body): Json<PatchJobRequest>,
) -> Result<Json<JobDetailResponse>, HttpAppError> {
    let job = patch_job_impl(&id, body.status, body.lease_epoch)?;
    Ok(Json(JobDetailResponse { job }))
}

fn patch_job_impl(
    id: &str,
    status: JobStatus,
    lease_epoch: Option<u64>,
) -> Result<JobRecord, HttpAppError> {
    let existing = store()
        .get(id)?
        .ok_or_else(|| HttpAppError::new(AppError::ApiNotFound(format!("job '{id}' not found"))))?;
    let now = crate::core::time::now();
    if let Err(err) = check_patch_lease_epoch(&existing, lease_epoch, now) {
        return Err(match err {
            PatchLeaseEpochError::NoLeaseOnJob => HttpAppError::new(AppError::ValidationError(
                "job has no lease fields; omit lease_epoch on PATCH".into(),
            )),
            PatchLeaseEpochError::Rejected => {
                trace_lease_reject(
                    id,
                    LeaseOperation::PatchCas,
                    LeaseSource::Api,
                    LeaseOutcome::Rejected,
                    "lease_epoch_rejected",
                    existing.lease_epoch,
                    lease_epoch,
                    Some(409),
                );
                HttpAppError::new(AppError::RestError {
                    code: "lease_epoch_rejected",
                    message: format!(
                        "lease_epoch does not match active lease for job '{id}' (Galaxy §4.3.1 CAS stub)"
                    ),
                })
                .with_status(StatusCode::CONFLICT)
            }
        });
    }
    let prior_status = existing.status;
    let job = store().update_status(id, status)?;
    if prior_status == JobStatus::Migrating && status == JobStatus::Leased {
        crate::grid::dispatch::re_migrate_prefetch_stub(Some(
            crate::memory::MemoryShardStore::global(),
        ));
    }
    Ok(job)
}

/// Positional entrypoint for the Topcoat write procedure (TC-9b).
#[cfg(feature = "topcoat-ui")]
pub(crate) async fn patch_job_from_args(
    id: String,
    status: String,
    lease_epoch: String,
) -> Result<String, HttpAppError> {
    let status = serde_json::from_value::<JobStatus>(serde_json::Value::String(status))
        .map_err(|_| HttpAppError::new(AppError::ValidationError("unknown job status".into())))?;
    let lease_epoch = if lease_epoch.trim().is_empty() {
        None
    } else {
        Some(lease_epoch.trim().parse::<u64>().map_err(|_| {
            HttpAppError::new(AppError::ValidationError(
                "lease_epoch must be a number".into(),
            ))
        })?)
    };
    let job = patch_job_impl(&id, status, lease_epoch)?;
    Ok(job.spec.id.0)
}
