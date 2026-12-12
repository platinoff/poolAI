//! PoolAI worker — virtual node client (FM-016).
//!
//! Phase 1: `POST /api/v1/discovery/register-remote`
//! Phase 2: `GET /health`, `POST /discovery/heartbeat-remote`
//! Phase 3: poll/complete virtual-node tasks + RAID distributed health wire

use axum::{extract::State, routing::get, Json, Router};
use poolai::job::JobLeaseConfig;
use poolai::raid::protocol::ProtocolMessage;
use poolai::workers::artifact_cache::{count_cached_probes, resolve_cache_dir, store_probe};
use poolai::workers::raid_artifact_probe::{build_probe_message, probe_bytes, probe_logical_name};
use poolai::workers::virtual_node_executor::{complete_task as resolve_task_outcome, TaskRuntime};
use serde::Deserialize;
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{error, info, warn};

#[derive(Debug, Clone)]
struct Args {
    worker_id: String,
    coordinator_url: String,
    advertise_address: String,
    advertise_port: u16,
    max_memory_mb: usize,
    register_interval_secs: u64,
    heartbeat_interval_secs: u64,
    channel: String,
    telegram_id: Option<String>,
    cache_dir: Option<PathBuf>,
    /// Optional bearer token for protected coordinator write APIs (UIX-8.2a).
    worker_token: Option<String>,
}

#[derive(Clone)]
struct WorkerRuntime {
    args: Args,
    tasks_polled: Arc<AtomicU64>,
    tasks_completed: Arc<AtomicU64>,
    coordinator_reachable: Arc<RwLock<bool>>,
    pool_api_reachable: Arc<RwLock<bool>>,
    raid_wire_ok: Arc<RwLock<bool>>,
    last_task: Arc<RwLock<Option<String>>>,
}

#[derive(Serialize)]
struct WorkerHealthResponse {
    status: &'static str,
    worker_id: String,
    role: &'static str,
    channel: String,
    coordinator_reachable: bool,
    pool_api_reachable: bool,
    raid_wire_ok: bool,
    tasks_polled: u64,
    tasks_completed: u64,
    last_task: Option<String>,
    cache_dir: Option<String>,
    cached_artifacts: usize,
}

#[derive(Deserialize)]
struct PollTasksResponse {
    task: Option<VirtualNodeTaskDto>,
    #[serde(default)]
    #[allow(dead_code)] // wire contract field; reserved for queue depth reporting
    pending: usize,
}

#[derive(Deserialize)]
struct VirtualNodeTaskDto {
    id: String,
    task_type: String,
    #[serde(default)]
    payload: serde_json::Value,
}

fn parse_args() -> Args {
    let mut worker_id: Option<String> = None;
    let mut coordinator_url = std::env::var("POOLAI_COORDINATOR_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8080".to_string());
    let mut advertise_address =
        std::env::var("POOLAI_WORKER_ADDRESS").unwrap_or_else(|_| "127.0.0.1".to_string());
    let mut advertise_port: u16 = std::env::var("POOLAI_WORKER_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let mut max_memory_mb: Option<usize> = None;
    let mut register_interval_secs: u64 = std::env::var("POOLAI_REGISTER_INTERVAL_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(120);
    let mut heartbeat_interval_secs: u64 = std::env::var("POOLAI_HEARTBEAT_INTERVAL_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(10);
    let mut channel =
        std::env::var("POOLAI_WORKER_CHANNEL").unwrap_or_else(|_| "telegram".to_string());
    let mut telegram_id = std::env::var("POOLAI_TELEGRAM_ID").ok();
    let mut worker_token = std::env::var("POOLAI_WORKER_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty());

    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--worker-id" => worker_id = it.next(),
            "--coordinator" => coordinator_url = it.next().unwrap_or(coordinator_url),
            "--address" => advertise_address = it.next().unwrap_or(advertise_address),
            "--port" => {
                advertise_port = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(advertise_port);
            }
            "--max-memory" => {
                max_memory_mb = it.next().and_then(|v| v.parse::<usize>().ok());
            }
            "--interval" => {
                register_interval_secs = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(register_interval_secs);
            }
            "--heartbeat-interval" => {
                heartbeat_interval_secs = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(heartbeat_interval_secs);
            }
            "--channel" => channel = it.next().unwrap_or(channel),
            "--telegram-id" => telegram_id = it.next(),
            "--token" => worker_token = it.next(),
            other if other.starts_with('-') => warn!("Ignoring unknown argument: {}", other),
            _ => {}
        }
    }

    if advertise_port == 0 {
        advertise_port = 9090;
    }

    Args {
        worker_id: worker_id.unwrap_or_else(|| format!("worker-{}", uuid::Uuid::new_v4())),
        coordinator_url: coordinator_url.trim_end_matches('/').to_string(),
        advertise_address,
        advertise_port,
        max_memory_mb: max_memory_mb.unwrap_or(2048),
        register_interval_secs,
        heartbeat_interval_secs,
        channel,
        telegram_id,
        cache_dir: resolve_cache_dir(),
        worker_token,
    }
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())
}

fn worker_protocol_version() -> String {
    std::env::var("POOLAI_PROTOCOL_VERSION")
        .unwrap_or_else(|_| poolai::grid::DEFAULT_COORDINATOR_PROTOCOL.to_string())
}

fn worker_build_id() -> String {
    std::env::var("POOLAI_BUILD_ID").unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_string())
}

fn registration_body(args: &Args) -> serde_json::Value {
    let mut metadata = HashMap::new();
    metadata.insert("channel".to_string(), args.channel.clone());
    metadata.insert("role".to_string(), "virtual_node".to_string());
    if let Some(tg) = &args.telegram_id {
        metadata.insert("telegram_id".to_string(), tg.clone());
    }

    serde_json::json!({
        "peer_id": args.worker_id,
        "address": args.advertise_address,
        "port": args.advertise_port,
        "protocol_version": worker_protocol_version(),
        "build_id": worker_build_id(),
        "capabilities": {
            "cpu_cores": num_cpus::get(),
            "memory_mb": args.max_memory_mb,
            "gpu_devices": [],
            "supports_tensor_parallelism": false,
            "supports_pipeline_parallelism": false,
        },
        "metadata": metadata,
    })
}

async fn register_remote(client: &reqwest::Client, args: &Args) -> Result<(), String> {
    let url = format!("{}/api/v1/discovery/register-remote", args.coordinator_url);
    let response = client
        .post(&url)
        .json(&registration_body(args))
        .send()
        .await
        .map_err(|e| format!("register-remote request failed: {e}"))?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(format!("register-remote HTTP {status}: {text}"));
    }
    if let Some(tg) = &args.telegram_id {
        bind_telegram_remote(client, args, tg).await?;
    }
    join_worker_pool(client, args).await?;
    Ok(())
}

async fn join_worker_pool(client: &reqwest::Client, args: &Args) -> Result<(), String> {
    let url = format!(
        "{}/api/v1/virtual-nodes/{}/pool/join",
        args.coordinator_url, args.worker_id
    );
    let body = serde_json::json!({
        "max_memory_mb": args.max_memory_mb,
        "max_concurrent_requests": 10,
    });
    let response = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("pool join request failed: {e}"))?;
    match response.status() {
        reqwest::StatusCode::CREATED => {
            info!("Joined coordinator worker pool as {}", args.worker_id);
            Ok(())
        }
        reqwest::StatusCode::SERVICE_UNAVAILABLE => {
            warn!("Coordinator pool not ready; worker stays discovery-only");
            Ok(())
        }
        status => {
            let text = response.text().await.unwrap_or_default();
            Err(format!("pool join HTTP {status}: {text}"))
        }
    }
}

async fn bind_telegram_remote(
    client: &reqwest::Client,
    args: &Args,
    telegram_user_id: &str,
) -> Result<(), String> {
    let url = format!(
        "{}/api/v1/virtual-nodes/telegram/bind",
        args.coordinator_url
    );
    let body = serde_json::json!({
        "telegram_user_id": telegram_user_id,
        "peer_id": args.worker_id,
    });
    let response = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("telegram bind request failed: {e}"))?;
    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(format!("telegram bind HTTP {status}: {text}"));
    }
    info!(
        "Telegram user {} bound to worker {}",
        telegram_user_id, args.worker_id
    );
    Ok(())
}

async fn heartbeat_remote(client: &reqwest::Client, args: &Args) -> Result<(), String> {
    let url = format!("{}/api/v1/discovery/heartbeat-remote", args.coordinator_url);
    let body = serde_json::json!({
        "peer_id": args.worker_id,
        "capabilities": {
            "cpu_cores": num_cpus::get(),
            "memory_mb": args.max_memory_mb,
            "gpu_devices": [],
            "supports_tensor_parallelism": false,
            "supports_pipeline_parallelism": false,
            "active_requests": 0,
            "capacity": 10,
            "current_load": 0.0,
        }
    });
    let response = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("heartbeat-remote failed: {e}"))?;

    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(format!("heartbeat-remote HTTP {status}: {text}"));
    }
    Ok(())
}

fn lease_renew_target(payload: &serde_json::Value) -> Option<(String, u64)> {
    let job_id = payload
        .get("job_id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())?
        .to_string();
    let lease_epoch = payload
        .get("lease_epoch")
        .and_then(|v| v.as_u64())
        .or_else(|| {
            payload
                .get("lease")
                .and_then(|l| l.get("epoch"))
                .and_then(|v| v.as_u64())
        })?;
    Some((job_id, lease_epoch))
}

fn lease_renew_interval_secs() -> u64 {
    JobLeaseConfig::from_env().lease_renew_interval_secs()
}

fn lease_renew_error_stops_loop(err: &str) -> bool {
    err.contains("409")
        || err.contains("lease_epoch_rejected")
        || err.contains("lease_already_active")
        || err.contains("lease_not_found")
}

/// Periodic renew while a leased task runs (PH-S116; interval from `JobLeaseConfig`).
async fn run_lease_renew_ticker(
    client: reqwest::Client,
    args: Args,
    job_id: String,
    lease_epoch: u64,
    interval_secs: u64,
) {
    if interval_secs == 0 {
        return;
    }
    let mut ticker = tokio::time::interval(Duration::from_secs(interval_secs));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    ticker.tick().await;
    loop {
        ticker.tick().await;
        match renew_job_lease(&client, &args, &job_id, lease_epoch).await {
            Ok(()) => info!(
                "Lease heartbeat: job_id={}, lease_epoch={}",
                job_id, lease_epoch
            ),
            Err(e) => {
                if lease_renew_error_stops_loop(&e) {
                    warn!("Lease renew loop stopped for {}: {}", job_id, e);
                    break;
                }
                warn!("Lease renew failed for {} (will retry): {}", job_id, e);
            }
        }
    }
}

struct LeaseRenewGuard {
    ticker: Option<tokio::task::JoinHandle<()>>,
}

impl LeaseRenewGuard {
    fn start(client: &reqwest::Client, args: &Args, job_id: &str, lease_epoch: u64) -> Self {
        let interval = lease_renew_interval_secs();
        let ticker = if interval > 0 {
            let client = client.clone();
            let args = args.clone();
            let job_id = job_id.to_string();
            Some(tokio::spawn(run_lease_renew_ticker(
                client,
                args,
                job_id,
                lease_epoch,
                interval,
            )))
        } else {
            None
        };
        Self { ticker }
    }
}

impl Drop for LeaseRenewGuard {
    fn drop(&mut self) {
        if let Some(handle) = self.ticker.take() {
            handle.abort();
        }
    }
}

async fn renew_job_lease(
    client: &reqwest::Client,
    args: &Args,
    job_id: &str,
    lease_epoch: u64,
) -> Result<(), String> {
    let url = format!(
        "{}/api/v1/jobs/{}/lease/renew",
        args.coordinator_url, job_id
    );
    let mut request = client
        .post(&url)
        .json(&serde_json::json!({ "lease_epoch": lease_epoch }));
    if let Some(token) = &args.worker_token {
        request = request.bearer_auth(token);
    }
    let response = request
        .send()
        .await
        .map_err(|e| format!("lease renew failed for job '{job_id}': {e}"))?;
    if !response.status().is_success() {
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        return Err(format!(
            "lease renew HTTP {status} for job '{job_id}': {text}"
        ));
    }
    Ok(())
}

async fn complete_task(
    client: &reqwest::Client,
    args: &Args,
    task_id: &str,
    status: &str,
    detail: Option<String>,
) -> Result<(), String> {
    let url = format!(
        "{}/api/v1/virtual-nodes/{}/tasks/{}/complete",
        args.coordinator_url, args.worker_id, task_id
    );
    let response = client
        .post(&url)
        .json(&serde_json::json!({ "status": status, "detail": detail }))
        .send()
        .await
        .map_err(|e| format!("task complete failed: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("task complete HTTP {}", response.status()));
    }
    Ok(())
}

async fn run_raid_health_check(client: &reqwest::Client, args: &Args) -> bool {
    let message = ProtocolMessage::health_check(args.worker_id.clone());
    let url = format!("{}/api/v1/raid/distributed/health", args.coordinator_url);
    match client.post(&url).json(&message).send().await {
        Ok(response) => response.status().is_success(),
        Err(e) => {
            warn!("RAID wire health_check failed: {}", e);
            false
        }
    }
}

async fn run_raid_artifact_probe(
    client: &reqwest::Client,
    args: &Args,
    payload: &serde_json::Value,
) -> bool {
    let bytes = match probe_bytes(payload) {
        Ok(b) => b,
        Err(e) => {
            warn!("RAID artifact probe bytes failed: {}", e);
            return false;
        }
    };
    let message = match build_probe_message(&args.worker_id, payload) {
        Ok(m) => m,
        Err(e) => {
            warn!("RAID artifact probe build failed: {}", e);
            return false;
        }
    };
    let url = format!(
        "{}/api/v1/raid/distributed/artifacts/replicate",
        args.coordinator_url
    );
    let wire_ok = match client.post(&url).json(&message).send().await {
        Ok(response) => response.status().is_success(),
        Err(e) => {
            warn!("RAID wire put_artifact probe failed: {}", e);
            false
        }
    };
    if wire_ok {
        if let Some(cache) = &args.cache_dir {
            let name = probe_logical_name(payload);
            match store_probe(cache, name, &bytes) {
                Ok(path) => info!("Cached probe artifact at {}", path.display()),
                Err(e) => warn!("Local artifact cache write failed: {}", e),
            }
        }
    }
    wire_ok
}

async fn fetch_pool_worker_count(client: &reqwest::Client, args: &Args) -> usize {
    let url = format!("{}/api/v1/workers", args.coordinator_url);
    let Ok(response) = client.get(&url).send().await else {
        return 0;
    };
    if !response.status().is_success() {
        return 0;
    }
    let Ok(body) = response.json::<Vec<serde_json::Value>>().await else {
        return 0;
    };
    body.len()
}

fn telegram_command_is(payload: &serde_json::Value, cmd: &str) -> bool {
    let text = payload
        .get("text")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    text.split_whitespace().next().unwrap_or(text) == cmd
}

async fn execute_task(
    client: &reqwest::Client,
    rt: &WorkerRuntime,
    task: VirtualNodeTaskDto,
) -> (String, bool) {
    let task_type = task.task_type.as_str();
    let mut runtime = TaskRuntime::default();

    let _lease_renew_guard = match lease_renew_target(&task.payload) {
        Some((job_id, lease_epoch)) => {
            match renew_job_lease(client, &rt.args, &job_id, lease_epoch).await {
                Ok(()) => info!(
                    "Lease renewed: job_id={}, lease_epoch={}",
                    job_id, lease_epoch
                ),
                Err(e) => warn!("Initial lease renew failed for {}: {}", job_id, e),
            }
            Some(LeaseRenewGuard::start(
                client,
                &rt.args,
                &job_id,
                lease_epoch,
            ))
        }
        None => None,
    };

    let run_raid_health = matches!(task_type, "raid_health_check")
        || (task_type == "telegram_command" && telegram_command_is(&task.payload, "/raid"));
    if run_raid_health {
        let ok = run_raid_health_check(client, &rt.args).await;
        *rt.raid_wire_ok.write().await = ok;
        runtime.raid_wire_ok = Some(ok);
    } else if task_type == "telegram_command" && telegram_command_is(&task.payload, "/status") {
        runtime.raid_wire_ok = Some(*rt.raid_wire_ok.read().await);
    }

    if matches!(task_type, "raid_artifact_probe") {
        let ok = run_raid_artifact_probe(client, &rt.args, &task.payload).await;
        runtime.raid_artifact_ok = Some(ok);
    }

    if matches!(task_type, "pool_workers_probe" | "telegram_command") {
        runtime.pool_worker_count = Some(fetch_pool_worker_count(client, &rt.args).await);
    }

    resolve_task_outcome(task_type, &task.payload, &runtime)
}

async fn poll_and_run_tasks(client: &reqwest::Client, rt: &WorkerRuntime) {
    let url = format!(
        "{}/api/v1/virtual-nodes/{}/tasks/poll",
        rt.args.coordinator_url, rt.args.worker_id
    );
    let Ok(response) = client.get(&url).send().await else {
        return;
    };
    if !response.status().is_success() {
        return;
    }
    let Ok(body) = response.json::<PollTasksResponse>().await else {
        return;
    };
    rt.tasks_polled.fetch_add(1, Ordering::Relaxed);

    let Some(task) = body.task else {
        return;
    };

    let task_id = task.id.clone();
    let task_type = task.task_type.clone();
    info!("Running task {} ({})", task_id, task_type);
    let (status, _ok) = execute_task(client, rt, task).await;
    if complete_task(client, &rt.args, &task_id, &status, Some(task_type.clone()))
        .await
        .is_ok()
    {
        rt.tasks_completed.fetch_add(1, Ordering::Relaxed);
        *rt.last_task.write().await = Some(format!("{task_type}:{status}"));
        info!("Task {} completed ({})", task_id, status);
    }
}

async fn poll_coordinator_links(client: &reqwest::Client, rt: &WorkerRuntime) {
    let health_url = format!("{}/api/v1/health", rt.args.coordinator_url);
    let health_ok = client
        .get(&health_url)
        .send()
        .await
        .map(|r| r.status().is_success())
        .unwrap_or(false);
    *rt.coordinator_reachable.write().await = health_ok;

    let pool_url = format!("{}/api/v1/workers", rt.args.coordinator_url);
    let pool_ok = client
        .get(&pool_url)
        .send()
        .await
        .map(|r| r.status().is_success())
        .unwrap_or(false);
    *rt.pool_api_reachable.write().await = pool_ok;
}

async fn health_handler(State(rt): State<Arc<WorkerRuntime>>) -> Json<WorkerHealthResponse> {
    Json(WorkerHealthResponse {
        status: "healthy",
        worker_id: rt.args.worker_id.clone(),
        role: "virtual_node",
        channel: rt.args.channel.clone(),
        coordinator_reachable: *rt.coordinator_reachable.read().await,
        pool_api_reachable: *rt.pool_api_reachable.read().await,
        raid_wire_ok: *rt.raid_wire_ok.read().await,
        tasks_polled: rt.tasks_polled.load(Ordering::Relaxed),
        tasks_completed: rt.tasks_completed.load(Ordering::Relaxed),
        last_task: rt.last_task.read().await.clone(),
        cache_dir: rt.args.cache_dir.as_ref().map(|p| p.display().to_string()),
        cached_artifacts: rt
            .args
            .cache_dir
            .as_ref()
            .map(|p| count_cached_probes(p))
            .unwrap_or(0),
    })
}

async fn run_health_server(rt: Arc<WorkerRuntime>) -> Result<(), String> {
    let app = Router::new()
        .route("/health", get(health_handler))
        .route("/api/v1/health", get(health_handler))
        .with_state(rt.clone());

    let addr = format!("{}:{}", rt.args.advertise_address, rt.args.advertise_port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .map_err(|e| format!("bind {addr}: {e}"))?;
    info!("Worker health server listening on http://{}", addr);
    axum::serve(listener, app)
        .await
        .map_err(|e| format!("health server: {e}"))?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let args = parse_args();
    let rt = Arc::new(WorkerRuntime {
        args: args.clone(),
        tasks_polled: Arc::new(AtomicU64::new(0)),
        tasks_completed: Arc::new(AtomicU64::new(0)),
        coordinator_reachable: Arc::new(RwLock::new(false)),
        pool_api_reachable: Arc::new(RwLock::new(false)),
        raid_wire_ok: Arc::new(RwLock::new(false)),
        last_task: Arc::new(RwLock::new(None)),
    });

    info!(
        "PoolAI virtual node: id={}, coordinator={}, health=http://{}:{}/health",
        args.worker_id, args.coordinator_url, args.advertise_address, args.advertise_port
    );

    let rt_server = rt.clone();
    tokio::spawn(async move {
        if let Err(e) = run_health_server(rt_server).await {
            error!("Health server exited: {}", e);
        }
    });

    let client = http_client()?;
    register_remote(&client, &args).await?;
    info!("Registered with coordinator (bootstrap tasks queued)");

    let mut ticks: u64 = 0;
    loop {
        poll_coordinator_links(&client, &rt).await;
        poll_and_run_tasks(&client, &rt).await;

        match heartbeat_remote(&client, &args).await {
            Ok(()) => tracing::debug!("Heartbeat OK"),
            Err(e) => {
                warn!("Heartbeat failed (will re-register): {}", e);
                if let Err(reg_err) = register_remote(&client, &args).await {
                    error!("Re-register failed: {}", reg_err);
                }
            }
        }

        ticks = ticks.saturating_add(1);
        let register_every = (args.register_interval_secs / args.heartbeat_interval_secs).max(1);
        if ticks.is_multiple_of(register_every) {
            if let Err(e) = register_remote(&client, &args).await {
                error!("Periodic re-register failed: {}", e);
            }
        }

        tokio::time::sleep(Duration::from_secs(args.heartbeat_interval_secs)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::extract::Path;
    use axum::http::StatusCode;
    use axum::routing::post;
    use serde_json::Value;
    use std::sync::Mutex;
    use tokio::time::{sleep, Duration};

    fn test_args(url: String) -> Args {
        Args {
            worker_id: "worker-test".into(),
            coordinator_url: url,
            advertise_address: "127.0.0.1".into(),
            advertise_port: 9090,
            max_memory_mb: 512,
            register_interval_secs: 120,
            heartbeat_interval_secs: 10,
            channel: "telegram".into(),
            telegram_id: None,
            cache_dir: None,
            worker_token: None,
        }
    }

    #[test]
    fn lease_renew_error_stops_on_epoch_conflict() {
        assert!(lease_renew_error_stops_loop(
            "lease renew HTTP 409 Conflict: lease_epoch_rejected"
        ));
        assert!(!lease_renew_error_stops_loop(
            "lease renew failed: connection refused"
        ));
    }

    #[test]
    fn lease_renew_target_parses_root_and_nested_epoch() {
        let root = serde_json::json!({ "job_id": "job-1", "lease_epoch": 3 });
        assert_eq!(lease_renew_target(&root), Some(("job-1".into(), 3)));

        let nested = serde_json::json!({ "job_id": "job-2", "lease": { "epoch": 9 } });
        assert_eq!(lease_renew_target(&nested), Some(("job-2".into(), 9)));

        let missing = serde_json::json!({ "job_id": "job-3" });
        assert_eq!(lease_renew_target(&missing), None);
    }

    #[tokio::test]
    async fn renew_job_lease_posts_epoch_payload() {
        let captured: Arc<Mutex<Option<(String, Value)>>> = Arc::new(Mutex::new(None));
        let captured_route = captured.clone();
        let app = Router::new().route(
            "/api/v1/jobs/{id}/lease/renew",
            post(move |Path(id): Path<String>, Json(body): Json<Value>| {
                let captured_route = captured_route.clone();
                async move {
                    *captured_route.lock().expect("lock") = Some((id, body));
                    (StatusCode::OK, Json(serde_json::json!({ "ok": true })))
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("local addr");
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let client = http_client().expect("client");
        let args = test_args(format!("http://{}", addr));
        renew_job_lease(&client, &args, "job-lease-1", 11)
            .await
            .expect("renew ok");

        for _ in 0..20 {
            if captured.lock().expect("lock").is_some() {
                break;
            }
            sleep(Duration::from_millis(20)).await;
        }
        let got = captured
            .lock()
            .expect("lock")
            .clone()
            .expect("captured request");
        assert_eq!(got.0, "job-lease-1");
        assert_eq!(got.1.get("lease_epoch").and_then(|v| v.as_u64()), Some(11));

        server.abort();
    }

    #[tokio::test]
    async fn renew_job_lease_sends_bearer_when_token_set() {
        let captured: Arc<Mutex<Option<Option<String>>>> = Arc::new(Mutex::new(None));
        let captured_route = captured.clone();
        let app = Router::new().route(
            "/api/v1/jobs/{id}/lease/renew",
            post(
                move |headers: axum::http::HeaderMap, Json(_body): Json<Value>| {
                    let captured_route = captured_route.clone();
                    async move {
                        *captured_route.lock().expect("lock") = Some(
                            headers
                                .get(axum::http::header::AUTHORIZATION)
                                .and_then(|v| v.to_str().ok())
                                .map(str::to_string),
                        );
                        (StatusCode::OK, Json(serde_json::json!({ "ok": true })))
                    }
                },
            ),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("local addr");
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let client = http_client().expect("client");
        let mut args = test_args(format!("http://{}", addr));
        args.worker_token = Some("worker-token".into());
        renew_job_lease(&client, &args, "job-lease-2", 3)
            .await
            .expect("renew ok");

        for _ in 0..20 {
            if captured.lock().expect("lock").is_some() {
                break;
            }
            sleep(Duration::from_millis(20)).await;
        }
        let got = captured.lock().expect("lock").clone().flatten();
        assert_eq!(got.as_deref(), Some("Bearer worker-token"));

        server.abort();
    }

    #[tokio::test]
    async fn lease_renew_ticker_fires_while_active() {
        let hits: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
        let hits_route = hits.clone();
        let app = Router::new().route(
            "/api/v1/jobs/{id}/lease/renew",
            post(move |Path(_id): Path<String>, Json(_body): Json<Value>| {
                let hits_route = hits_route.clone();
                async move {
                    hits_route.fetch_add(1, Ordering::Relaxed);
                    (StatusCode::OK, Json(serde_json::json!({ "ok": true })))
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("local addr");
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let client = http_client().expect("client");
        let args = test_args(format!("http://{}", addr));
        let handle = tokio::spawn(run_lease_renew_ticker(
            client,
            args,
            "job-ticker".into(),
            5,
            1,
        ));
        sleep(Duration::from_millis(2_350)).await;
        handle.abort();
        let _ = handle.await;

        assert!(
            hits.load(Ordering::Relaxed) >= 2,
            "expected periodic renews while task active"
        );
        server.abort();
    }
}
