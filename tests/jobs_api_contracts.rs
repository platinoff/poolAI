//! JSON shape and lifecycle checks for `GET/POST/PATCH /api/v1/jobs` (FM-026).

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use axum::Router;
use poolai::core::state::ApiContext;
use poolai::network::api::create_api_routes;
use poolai::network::auth::{generate_token, UserRole};
use serde_json::{json, Value};
use tower::ServiceExt;

fn jobs_app() -> Router {
    Router::new()
        .nest("/api/v1", create_api_routes())
        .with_state(ApiContext::default())
}

fn token_for(role: UserRole) -> String {
    generate_token("jobs-contract-user", role).expect("token")
}

fn assert_structured_error(v: &Value) {
    assert!(
        v.get("error").is_some(),
        "expected structured JSON error: {v:?}"
    );
}

async fn request_json_with_auth(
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
        serde_json::from_slice(&bytes).expect("JSON body")
    };
    (status, v)
}

/// Contract helper: jobs write calls are authenticated as admin by default
/// (UIX-8.2a); reads ignore the header.
async fn request_json(
    app: &Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let admin = token_for(UserRole::Admin);
    request_json_with_auth(app, method, uri, body, Some(&admin)).await
}

#[tokio::test]
async fn jobs_list_json_shape() {
    let app = jobs_app();
    let (status, v) = request_json(&app, "GET", "/api/v1/jobs", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        v.get("store_backend").and_then(|x| x.as_str()).is_some(),
        "list response missing store_backend: {v:?}"
    );
    let jobs = v
        .get("jobs")
        .and_then(|x| x.as_array())
        .expect("`jobs` array");
    if let Some(first) = jobs.first() {
        let o = first.as_object().expect("job summary object");
        for key in ["id", "kind", "status", "created_at"] {
            assert!(o.contains_key(key), "job summary missing `{key}`: {o:?}");
        }
    }
}

#[tokio::test]
async fn jobs_create_get_and_patch_lifecycle() {
    let app = jobs_app();

    let (create_status, created) = request_json(
        &app,
        "POST",
        "/api/v1/jobs",
        Some(json!({
            "kind": "inference",
            "priority": 10,
            "input_artifact_ids": ["artifact-a"]
        })),
    )
    .await;
    assert_eq!(create_status, StatusCode::CREATED);
    let summary = created.as_object().expect("create response object");
    for key in ["id", "kind", "status", "created_at"] {
        assert!(
            summary.contains_key(key),
            "create job summary missing `{key}`: {summary:?}"
        );
    }
    assert_eq!(
        summary.get("kind").and_then(|k| k.as_str()),
        Some("inference")
    );
    assert_eq!(
        summary.get("status").and_then(|s| s.as_str()),
        Some("scheduled"),
        "POST /jobs auto-schedules submitted → scheduled (FM-020; Leased when worker+lease)"
    );
    let id = summary
        .get("id")
        .and_then(|x| x.as_str())
        .expect("job id")
        .to_string();

    let (get_status, detail) = request_json(&app, "GET", &format!("/api/v1/jobs/{id}"), None).await;
    assert_eq!(get_status, StatusCode::OK);
    let job = detail
        .get("job")
        .and_then(|x| x.as_object())
        .expect("`job` object in detail");
    assert_eq!(
        job.get("status").and_then(|s| s.as_str()),
        Some("scheduled")
    );
    let spec = job
        .get("spec")
        .and_then(|x| x.as_object())
        .expect("job.spec object");
    for key in ["id", "kind", "resources", "priority", "input_artifact_ids"] {
        assert!(spec.contains_key(key), "job.spec missing `{key}`: {spec:?}");
    }
    assert_eq!(spec.get("id").and_then(|x| x.as_str()), Some(id.as_str()));
    let artifacts = spec
        .get("input_artifact_ids")
        .and_then(|x| x.as_array())
        .expect("input_artifact_ids array");
    assert!(
        artifacts.iter().any(|a| a.as_str() == Some("artifact-a")),
        "expected artifact-a in spec: {artifacts:?}"
    );

    let (patch_status, patched) = request_json(
        &app,
        "PATCH",
        &format!("/api/v1/jobs/{id}"),
        Some(json!({ "status": "executing" })),
    )
    .await;
    assert_eq!(patch_status, StatusCode::OK);
    assert_eq!(
        patched
            .get("job")
            .and_then(|j| j.get("status"))
            .and_then(|s| s.as_str()),
        Some("executing")
    );

    let (schedule_status, tick) = request_json(&app, "POST", "/api/v1/jobs/schedule", None).await;
    assert_eq!(schedule_status, StatusCode::OK);
    assert!(
        tick.get("scheduled").and_then(|n| n.as_u64()).is_some(),
        "schedule tick missing `scheduled` count: {tick:?}"
    );
}

#[tokio::test]
async fn jobs_patch_invalid_transition_returns_400() {
    let app = jobs_app();

    let (_, created) = request_json(
        &app,
        "POST",
        "/api/v1/jobs",
        Some(json!({ "kind": "training" })),
    )
    .await;
    let id = created
        .get("id")
        .and_then(|x| x.as_str())
        .expect("job id")
        .to_string();

    let (status, err_body) = request_json(
        &app,
        "PATCH",
        &format!("/api/v1/jobs/{id}"),
        Some(json!({ "status": "completed" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_structured_error(&err_body);
}

#[tokio::test]
async fn jobs_patch_migrating_lifecycle_roundtrip() {
    let app = jobs_app();

    let (_, created) = request_json(
        &app,
        "POST",
        "/api/v1/jobs",
        Some(json!({ "kind": "inference" })),
    )
    .await;
    let id = created
        .get("id")
        .and_then(|x| x.as_str())
        .expect("job id")
        .to_string();

    let (_, acquired) = request_json(
        &app,
        "POST",
        &format!("/api/v1/jobs/{id}/lease"),
        Some(json!({ "lease_owner": "worker-migrate" })),
    )
    .await;
    assert_eq!(
        acquired
            .get("job")
            .and_then(|j| j.get("status"))
            .and_then(|s| s.as_str()),
        Some("leased")
    );

    let (migrating_status, migrating_body) = request_json(
        &app,
        "PATCH",
        &format!("/api/v1/jobs/{id}"),
        Some(json!({ "status": "migrating" })),
    )
    .await;
    assert_eq!(migrating_status, StatusCode::OK);
    assert_eq!(
        migrating_body
            .get("job")
            .and_then(|j| j.get("status"))
            .and_then(|s| s.as_str()),
        Some("migrating")
    );

    let (executing_status, executing_body) = request_json(
        &app,
        "PATCH",
        &format!("/api/v1/jobs/{id}"),
        Some(json!({ "status": "executing" })),
    )
    .await;
    assert_eq!(executing_status, StatusCode::OK);
    assert_eq!(
        executing_body
            .get("job")
            .and_then(|j| j.get("status"))
            .and_then(|s| s.as_str()),
        Some("executing")
    );
}

#[tokio::test]
async fn jobs_create_with_optional_lease_fields_roundtrip() {
    let app = jobs_app();
    let expires = "2026-12-31T23:59:59Z";

    let (create_status, created) = request_json(
        &app,
        "POST",
        "/api/v1/jobs",
        Some(json!({
            "kind": "inference",
            "lease_owner": "worker-lease-e2e",
            "lease_epoch": 7,
            "lease_expires_at": expires
        })),
    )
    .await;
    assert_eq!(create_status, StatusCode::CREATED);
    let summary = created.as_object().expect("create response");
    assert_eq!(
        summary.get("lease_owner").and_then(|x| x.as_str()),
        Some("worker-lease-e2e")
    );
    assert_eq!(summary.get("lease_epoch").and_then(|x| x.as_u64()), Some(7));
    assert_eq!(
        summary.get("lease_expires_at").and_then(|x| x.as_str()),
        Some(expires)
    );

    let id = summary
        .get("id")
        .and_then(|x| x.as_str())
        .expect("job id")
        .to_string();
    let (_, detail) = request_json(&app, "GET", &format!("/api/v1/jobs/{id}"), None).await;
    let job = detail
        .get("job")
        .and_then(|x| x.as_object())
        .expect("job detail");
    assert_eq!(
        job.get("lease_owner").and_then(|x| x.as_str()),
        Some("worker-lease-e2e")
    );
    assert_eq!(job.get("lease_epoch").and_then(|x| x.as_u64()), Some(7));
    assert_eq!(
        job.get("lease_expires_at").and_then(|x| x.as_str()),
        Some(expires)
    );
}

#[tokio::test]
async fn jobs_patch_lease_epoch_cas_guard() {
    let app = jobs_app();
    let expires = "2026-12-31T23:59:59Z";

    let (_, created) = request_json(
        &app,
        "POST",
        "/api/v1/jobs",
        Some(json!({
            "kind": "inference",
            "lease_owner": "worker-cas",
            "lease_epoch": 11,
            "lease_expires_at": expires
        })),
    )
    .await;
    let id = created
        .get("id")
        .and_then(|x| x.as_str())
        .expect("job id")
        .to_string();

    let (ok_status, _) = request_json(
        &app,
        "PATCH",
        &format!("/api/v1/jobs/{id}"),
        Some(json!({ "status": "executing", "lease_epoch": 11 })),
    )
    .await;
    assert_eq!(ok_status, StatusCode::OK);

    let (reject_status, reject_body) = request_json(
        &app,
        "PATCH",
        &format!("/api/v1/jobs/{id}"),
        Some(json!({ "status": "verifying", "lease_epoch": 10 })),
    )
    .await;
    assert_eq!(reject_status, StatusCode::CONFLICT);
    assert_eq!(
        reject_body
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(|c| c.as_str()),
        Some("lease_epoch_rejected")
    );

    let (_, no_lease) = request_json(
        &app,
        "POST",
        "/api/v1/jobs",
        Some(json!({ "kind": "training" })),
    )
    .await;
    let plain_id = no_lease
        .get("id")
        .and_then(|x| x.as_str())
        .expect("plain job id")
        .to_string();
    let (bad_status, _) = request_json(
        &app,
        "PATCH",
        &format!("/api/v1/jobs/{plain_id}"),
        Some(json!({ "status": "executing", "lease_epoch": 1 })),
    )
    .await;
    assert_eq!(bad_status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn jobs_acquire_lease_explicit_api() {
    let app = jobs_app();

    let (_, created) = request_json(
        &app,
        "POST",
        "/api/v1/jobs",
        Some(json!({ "kind": "inference" })),
    )
    .await;
    let id = created
        .get("id")
        .and_then(|x| x.as_str())
        .expect("job id")
        .to_string();

    let (acquire_status, acquired) = request_json(
        &app,
        "POST",
        &format!("/api/v1/jobs/{id}/lease"),
        Some(json!({ "lease_owner": "worker-explicit" })),
    )
    .await;
    assert_eq!(acquire_status, StatusCode::OK);
    let job = acquired
        .get("job")
        .and_then(|x| x.as_object())
        .expect("job detail");
    assert_eq!(job.get("status").and_then(|x| x.as_str()), Some("leased"));
    assert_eq!(
        job.get("lease_owner").and_then(|x| x.as_str()),
        Some("worker-explicit")
    );
    assert_eq!(job.get("lease_epoch").and_then(|x| x.as_u64()), Some(1));
    assert!(job
        .get("lease_expires_at")
        .and_then(|x| x.as_str())
        .is_some());

    let (conflict_status, conflict_body) = request_json(
        &app,
        "POST",
        &format!("/api/v1/jobs/{id}/lease"),
        Some(json!({ "lease_owner": "worker-explicit" })),
    )
    .await;
    assert_eq!(conflict_status, StatusCode::CONFLICT);
    assert_eq!(
        conflict_body
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(|c| c.as_str()),
        Some("lease_already_active")
    );
}

#[tokio::test]
async fn jobs_renew_lease_extends_expiry() {
    let app = jobs_app();

    let (_, created) = request_json(
        &app,
        "POST",
        "/api/v1/jobs",
        Some(json!({ "kind": "inference" })),
    )
    .await;
    let id = created
        .get("id")
        .and_then(|x| x.as_str())
        .expect("job id")
        .to_string();

    let (_, acquired) = request_json(
        &app,
        "POST",
        &format!("/api/v1/jobs/{id}/lease"),
        Some(json!({ "lease_owner": "worker-renew" })),
    )
    .await;
    let epoch = acquired
        .get("job")
        .and_then(|j| j.get("lease_epoch"))
        .and_then(|x| x.as_u64())
        .expect("lease_epoch");
    let expires_before = acquired
        .get("job")
        .and_then(|j| j.get("lease_expires_at"))
        .and_then(|x| x.as_str())
        .expect("lease_expires_at")
        .to_string();

    let (renew_status, renewed) = request_json(
        &app,
        "POST",
        &format!("/api/v1/jobs/{id}/lease/renew"),
        Some(json!({ "lease_epoch": epoch })),
    )
    .await;
    assert_eq!(renew_status, StatusCode::OK);
    let expires_after = renewed
        .get("job")
        .and_then(|j| j.get("lease_expires_at"))
        .and_then(|x| x.as_str())
        .expect("renewed expires");
    assert_ne!(expires_after, expires_before);

    let (reject_status, _) = request_json(
        &app,
        "POST",
        &format!("/api/v1/jobs/{id}/lease/renew"),
        Some(json!({ "lease_epoch": epoch.saturating_sub(1) })),
    )
    .await;
    assert_eq!(reject_status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn jobs_renew_without_acquire_returns_400() {
    let app = jobs_app();

    let (_, created) = request_json(
        &app,
        "POST",
        "/api/v1/jobs",
        Some(json!({ "kind": "inference" })),
    )
    .await;
    let id = created
        .get("id")
        .and_then(|x| x.as_str())
        .expect("job id")
        .to_string();

    let (status, err_body) = request_json(
        &app,
        "POST",
        &format!("/api/v1/jobs/{id}/lease/renew"),
        Some(json!({ "lease_epoch": 1 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let msg = err_body
        .get("error")
        .and_then(|e| e.get("message"))
        .and_then(|m| m.as_str())
        .or_else(|| err_body.get("message").and_then(|m| m.as_str()))
        .unwrap_or("");
    assert!(msg.to_ascii_lowercase().contains("acquire lease"));
}

#[tokio::test]
async fn jobs_patch_executing_migrating_roundtrip() {
    let app = jobs_app();

    let (_, created) = request_json(
        &app,
        "POST",
        "/api/v1/jobs",
        Some(json!({ "kind": "inference" })),
    )
    .await;
    let id = created
        .get("id")
        .and_then(|x| x.as_str())
        .expect("job id")
        .to_string();

    let (_, acquired) = request_json(
        &app,
        "POST",
        &format!("/api/v1/jobs/{id}/lease"),
        Some(json!({ "lease_owner": "worker-migrate-b" })),
    )
    .await;
    assert_eq!(
        acquired
            .get("job")
            .and_then(|j| j.get("status"))
            .and_then(|s| s.as_str()),
        Some("leased")
    );

    let (to_migrating_status, to_migrating) = request_json(
        &app,
        "PATCH",
        &format!("/api/v1/jobs/{id}"),
        Some(json!({ "status": "migrating" })),
    )
    .await;
    assert_eq!(to_migrating_status, StatusCode::OK);

    let (to_executing_status, to_executing) = request_json(
        &app,
        "PATCH",
        &format!("/api/v1/jobs/{id}"),
        Some(json!({ "status": "executing" })),
    )
    .await;
    assert_eq!(to_executing_status, StatusCode::OK);
    assert_eq!(
        to_executing
            .get("job")
            .and_then(|j| j.get("status"))
            .and_then(|s| s.as_str()),
        Some("executing")
    );

    let (back_status, back) = request_json(
        &app,
        "PATCH",
        &format!("/api/v1/jobs/{id}"),
        Some(json!({ "status": "migrating" })),
    )
    .await;
    assert_eq!(back_status, StatusCode::OK);
    assert_eq!(
        back.get("job")
            .and_then(|j| j.get("status"))
            .and_then(|s| s.as_str()),
        Some("migrating")
    );
    assert_eq!(
        to_migrating
            .get("job")
            .and_then(|j| j.get("status"))
            .and_then(|s| s.as_str()),
        Some("migrating")
    );
}

#[tokio::test]
async fn jobs_get_unknown_returns_404() {
    let app = jobs_app();
    let (status, v) = request_json(
        &app,
        "GET",
        "/api/v1/jobs/00000000-0000-0000-0000-000000000099",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_structured_error(&v);
}

// ---- UIX-8.2a: jobs write auth + role/permission guard ----

#[tokio::test]
async fn jobs_write_without_token_returns_401() {
    let app = jobs_app();
    for (method, uri, body) in [
        ("POST", "/api/v1/jobs", Some(json!({ "kind": "inference" }))),
        ("POST", "/api/v1/jobs/schedule", None),
        (
            "PATCH",
            "/api/v1/jobs/00000000-0000-0000-0000-000000000099",
            Some(json!({ "status": "executing" })),
        ),
        (
            "POST",
            "/api/v1/jobs/00000000-0000-0000-0000-000000000099/lease",
            Some(json!({ "lease_owner": "w" })),
        ),
        (
            "POST",
            "/api/v1/jobs/00000000-0000-0000-0000-000000000099/lease/renew",
            Some(json!({ "lease_epoch": 1 })),
        ),
    ] {
        let (status, v) = request_json_with_auth(&app, method, uri, body, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
        assert_structured_error(&v);
    }
}

#[tokio::test]
async fn jobs_write_viewer_returns_403() {
    let app = jobs_app();
    let viewer = token_for(UserRole::Viewer);
    let (status, v) = request_json_with_auth(
        &app,
        "POST",
        "/api/v1/jobs",
        Some(json!({ "kind": "inference" })),
        Some(&viewer),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_structured_error(&v);

    let (lease_status, lease_v) = request_json_with_auth(
        &app,
        "POST",
        "/api/v1/jobs/00000000-0000-0000-0000-000000000099/lease",
        Some(json!({ "lease_owner": "w" })),
        Some(&viewer),
    )
    .await;
    assert_eq!(lease_status, StatusCode::FORBIDDEN);
    assert_structured_error(&lease_v);
}

#[tokio::test]
async fn jobs_write_operator_and_admin_allowed() {
    let app = jobs_app();
    let operator = token_for(UserRole::Operator);
    let (op_status, op_body) = request_json_with_auth(
        &app,
        "POST",
        "/api/v1/jobs",
        Some(json!({ "kind": "inference" })),
        Some(&operator),
    )
    .await;
    assert_eq!(op_status, StatusCode::CREATED, "{op_body:?}");

    let admin = token_for(UserRole::Admin);
    let (admin_status, admin_body) = request_json_with_auth(
        &app,
        "POST",
        "/api/v1/jobs",
        Some(json!({ "kind": "inference" })),
        Some(&admin),
    )
    .await;
    assert_eq!(admin_status, StatusCode::CREATED, "{admin_body:?}");
}
