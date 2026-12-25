//! TC-9a/TC-9b: Topcoat UI shell behind the optional `topcoat-ui` feature.
//!
//! Topcoat serves the migrated read-only pages and forwards everything else to
//! the existing axum app via `TowerRoute`, so `/api` and the not-yet-migrated
//! `/ui` pages keep working unchanged. Specific Topcoat routes win over the
//! catch-all (proven in the `topcoat-pilot` bin, 2026-12-15).

use std::collections::HashMap;
use std::future::Future;

use topcoat::{
    context::{try_context, Cx},
    router::{
        error::{forbidden, unauthorized},
        page,
        tower::TowerRoute,
        Router,
    },
    runtime::procedure,
    view::{view, View},
};

use crate::core::state::ApiContext;
use crate::memory::{memory_shard_from_raid, MemoryShardId, MemoryShardRef, MemoryShardStore};
use crate::network::auth::{has_any_permission, validate_token, Claims};
use crate::rewards::{RewardLevel, RewardType};
use crate::services::rewards_service::RewardsService;

const POLL_TEMPLATE: &str = r#"
async function poll(id, url) {
  const el = document.getElementById(id);
  try {
    const r = await fetch(url, {credentials: 'same-origin'});
    const j = await r.json();
    el.innerHTML = '';
    const pre = document.createElement('pre');
    pre.textContent = JSON.stringify(j, null, 2);
    el.appendChild(pre);
  } catch (e) {
    el.textContent = 'fetch error: ' + e;
  }
}
__CALLS__
"#;

/// Builds the polling script for `(div id, api url)` pairs.
fn poll_script(targets: &[(&str, &str)]) -> String {
    let mut calls = String::new();
    for (id, url) in targets {
        calls.push_str(&format!("poll('{id}', '{url}');\n"));
        calls.push_str(&format!(
            "setInterval(() => poll('{id}', '{url}'), 5000);\n"
        ));
    }
    POLL_TEMPLATE.replace("__CALLS__", &calls)
}

/// Wraps the existing axum app: Topcoat owns the migrated pages, everything
/// else falls through to axum unchanged.
///
/// `state` registers [`ApiContext`] in the request context for the write
/// procedures; the unit tests pass `None` unless they exercise a write.
pub fn topcoat_router(app: axum::Router, state: Option<ApiContext>) -> Router {
    let builder = Router::builder()
        .page(status)
        .page(health)
        .page(metrics)
        .page(jobs)
        .page(memory)
        .page(discovery)
        .page(rewards)
        .page(ops)
        .page(instances)
        .page(topology)
        .page(grid)
        .page(workers)
        .page(libs)
        .page(vm_page)
        .page(raid)
        .page(help)
        .page(admin_workers)
        .page(admin_instances)
        .page(admin_dashboard)
        .page(admin_audit)
        .route(memory_register)
        .route(reward_create)
        .route(job_create)
        .route(job_schedule)
        .route(user_create)
        .route(vm_create)
        .route(job_lease)
        .route(job_lease_renew)
        .route(job_patch)
        .route(raid_artifact_create)
        .route(raid_artifact_delete)
        .route(instance_create)
        .route(instance_delete)
        .route(vm_delete)
        .route(vm_action)
        .route(worker_create)
        .route(worker_delete)
        .route(library_install)
        .route(secrets_rotate);
    // Tenant management needs the enterprise API surface
    // (`ApiContext::tenant_manager`), so it is registered only when that
    // feature is compiled in - same as the legacy `/ui/admin/tenants` route.
    #[cfg(feature = "enterprise")]
    let builder = builder
        .page(admin_tenants)
        .page(admin_ai_ml)
        .page(admin_telegram_seats)
        .page(admin_seed_inventory)
        .page(admin_security_advisories)
        .page(admin_grid_verification)
        .page(admin_grid_replication_pricing)
        .page(admin_payout_batch)
        .page(admin_network_profiles)
        .page(admin_vm_page)
        .page(admin_security)
        .page(admin_monitoring)
        .route(tenant_create)
        .route(tenant_update)
        .route(tenant_delete)
        .route(advisory_acknowledge)
        .route(oauth2_provider_create)
        .route(oauth2_provider_update)
        .route(oauth2_provider_delete)
        .route(saml_provider_create)
        .route(saml_provider_update)
        .route(saml_provider_delete)
        .route(security_policy_create)
        .route(security_policy_update)
        .route(security_policy_delete)
        .route(monitoring_alert_acknowledge)
        .route(monitoring_dashboard_create)
        .route(monitoring_alert_rule_create);
    let builder = builder.route(TowerRoute::any("/{*rest}", app));
    let mut builder = builder;
    if let Some(state) = state {
        builder = builder.with(state);
    }
    builder.build()
}

/// The read-only pages served by Topcoat (also the parity-test list).
pub const MIGRATED_PAGES: &[&str] = &[
    "/ui/status",
    "/ui/health",
    "/ui/metrics",
    "/ui/jobs",
    "/ui/memory",
    "/ui/discovery",
    "/ui/rewards",
    "/ui/ops",
    "/ui/instances",
    "/ui/topology",
    "/ui/grid",
    "/ui/workers",
    "/ui/libs",
    "/ui/vm",
    "/ui/raid",
    "/ui/help",
    "/admin",
    "/admin/audit",
    "/admin/workers",
];

fn page_doc<'a>(cx: &'a Cx, title: &'a str, script: String) -> impl View + 'a {
    let _ = cx;
    view! {
        <!DOCTYPE html>
        <html>
            <head><title>(title)</title></head>
            <body>
                <div id="data"></div>
                <div id="data2"></div>
                <div id="data3"></div>
                <script>(script)</script>
            </body>
        </html>
    }
}

#[page("/ui/status")]
async fn status(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Status",
        poll_script(&[("data", "/api/v1/status")]),
    ))
}

#[page("/ui/health")]
async fn health(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Health",
        poll_script(&[("data", "/api/v1/health")]),
    ))
}

#[page("/ui/metrics")]
async fn metrics(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Metrics",
        poll_script(&[("data", "/api/v1/metrics")]),
    ))
}

#[page("/ui/jobs")]
async fn jobs(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Jobs",
        poll_script(&[("data", "/api/v1/jobs")]),
    ))
}

/// Polling + register form glue for the memory write page (TC-9b).
fn memory_script() -> String {
    format!(
        r#"{}
document.getElementById('memory-register').addEventListener('submit', async (event) => {{
  event.preventDefault();
  const status = document.getElementById('memory-register-status');
  const token = localStorage.getItem('poolai_token') || '';
  const args = [
    document.getElementById('memory-artifact-id').value.trim(),
    document.getElementById('memory-version').value.trim(),
    document.getElementById('memory-shard-id').value.trim(),
    document.getElementById('memory-raid-name').value.trim(),
  ];
  try {{
    const response = await fetch('/api/topcoat/memory/register', {{
      method: 'POST',
      headers: {{
        'content-type': 'application/json',
        'authorization': token ? 'Bearer ' + token : '',
      }},
      body: JSON.stringify(args),
    }});
    status.textContent = response.ok
      ? 'Shard registered.'
      : 'Registration failed (' + response.status + ').';
  }} catch (error) {{
    status.textContent = 'fetch error: ' + error;
  }}
}});
"#,
        poll_script(&[("data", "/api/v1/memory/shards")])
    )
}

#[page("/ui/memory")]
async fn memory(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Memory")</title></head>
            <body>
                <div id="data"></div>
                <div id="data2"></div>
                <div id="data3"></div>
                <form id="memory-register">
                    <h2>("Register shard")</h2>
                    <input id="memory-artifact-id" placeholder="artifact_id" required="required">
                    <input id="memory-version" placeholder="version" required="required">
                    <input id="memory-shard-id" placeholder="shard_id (optional)">
                    <input id="memory-raid-name" placeholder="raid_logical_name (optional)">
                    <button type="submit">("Register")</button>
                    <p id="memory-register-status" role="status"></p>
                </form>
                <script>(memory_script())</script>
            </body>
        </html>
    })
}

#[page("/ui/discovery")]
async fn discovery(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Discovery",
        poll_script(&[
            ("data", "/api/v1/discovery/peers"),
            ("data2", "/api/v1/discovery/virtual-nodes"),
        ]),
    ))
}

#[page("/ui/rewards")]
async fn rewards(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Rewards",
        poll_script(&[("data", "/api/v1/rewards")]),
    ))
}

#[page("/ui/ops")]
async fn ops(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Ops",
        poll_script(&[("data", "/api/v1/ops/ratio96")]),
    ))
}

#[page("/ui/instances")]
async fn instances(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Instances",
        poll_script(&[("data", "/api/v1/instance")]),
    ))
}

#[page("/ui/topology")]
async fn topology(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Topology",
        poll_script(&[("data", "/api/v1/topology/nodes")]),
    ))
}

#[page("/ui/grid")]
async fn grid(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Grid",
        poll_script(&[
            ("data", "/api/v1/grid/seed-inventory"),
            ("data2", "/api/v1/grid/trust-metrics"),
            ("data3", "/api/v1/grid/governance-metrics"),
        ]),
    ))
}

/// Polling + create/delete form glue for the workers page (TC-9b).
fn workers_script() -> String {
    format!(
        r#"{}
document.getElementById('worker-create').addEventListener('submit', async (event) => {{
  event.preventDefault();
  const status = document.getElementById('worker-create-status');
  const token = localStorage.getItem('poolai_token') || '';
  const payload = {{
    worker_id: document.getElementById('worker-id').value.trim(),
    max_concurrent_requests: parseInt(document.getElementById('worker-max-concurrent').value, 10) || 10,
    request_timeout_ms: parseInt(document.getElementById('worker-timeout').value, 10) || 5000,
  }};
  try {{
    const response = await fetch('/api/topcoat/workers/create', {{
      method: 'POST',
      headers: {{
        'content-type': 'application/json',
        'authorization': token ? 'Bearer ' + token : '',
      }},
      body: JSON.stringify([JSON.stringify(payload)]),
    }});
    status.textContent = response.ok
      ? 'Worker created.'
      : 'Create failed (' + response.status + ').';
  }} catch (error) {{
    status.textContent = 'fetch error: ' + error;
  }}
}});
document.getElementById('worker-delete').addEventListener('submit', async (event) => {{
  event.preventDefault();
  const status = document.getElementById('worker-delete-status');
  const token = localStorage.getItem('poolai_token') || '';
  const id = document.getElementById('worker-delete-id').value.trim();
  try {{
    const response = await fetch('/api/topcoat/workers/delete', {{
      method: 'POST',
      headers: {{
        'content-type': 'application/json',
        'authorization': token ? 'Bearer ' + token : '',
      }},
      body: JSON.stringify([id]),
    }});
    status.textContent = response.ok
      ? 'Worker deleted.'
      : 'Delete failed (' + response.status + ').';
  }} catch (error) {{
    status.textContent = 'fetch error: ' + error;
  }}
}});
"#,
        poll_script(&[("data", "/api/v1/workers")])
    )
}

#[page("/ui/workers")]
async fn workers(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Workers")</title></head>
            <body>
                <div id="data"></div>
                <form id="worker-create">
                    <h2>("Create worker")</h2>
                    <input id="worker-id" placeholder="worker_id" required="required">
                    <input id="worker-max-concurrent" placeholder="max_concurrent_requests (default 10)">
                    <input id="worker-timeout" placeholder="request_timeout_ms (default 5000)">
                    <button type="submit">("Create")</button>
                    <p id="worker-create-status" role="status"></p>
                </form>
                <form id="worker-delete">
                    <h2>("Delete worker")</h2>
                    <input id="worker-delete-id" placeholder="worker_id" required="required">
                    <button type="submit">("Delete")</button>
                    <p id="worker-delete-status" role="status"></p>
                </form>
                <script>(workers_script())</script>
            </body>
        </html>
    })
}

/// Polling + install form glue for the libraries page (TC-9b).
fn libs_script() -> String {
    format!(
        r#"{}
document.getElementById('lib-install').addEventListener('submit', async (event) => {{
  event.preventDefault();
  const status = document.getElementById('lib-install-status');
  const token = localStorage.getItem('poolai_token') || '';
  const name = document.getElementById('lib-name').value.trim();
  const version = document.getElementById('lib-version').value.trim() || 'latest';
  try {{
    const response = await fetch('/api/topcoat/libs/install', {{
      method: 'POST',
      headers: {{
        'content-type': 'application/json',
        'authorization': token ? 'Bearer ' + token : '',
      }},
      body: JSON.stringify([name, version]),
    }});
    status.textContent = response.ok
      ? 'Library install requested.'
      : 'Install failed (' + response.status + ').';
  }} catch (error) {{
    status.textContent = 'fetch error: ' + error;
  }}
}});
"#,
        poll_script(&[("data", "/api/v1/libraries")])
    )
}

#[page("/ui/libs")]
async fn libs(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Libraries")</title></head>
            <body>
                <div id="data"></div>
                <form id="lib-install">
                    <h2>("Install library")</h2>
                    <input id="lib-name" placeholder="name" required="required">
                    <input id="lib-version" placeholder="version (default latest)">
                    <button type="submit">("Install")</button>
                    <p id="lib-install-status" role="status"></p>
                </form>
                <script>(libs_script())</script>
            </body>
        </html>
    })
}

/// Polling + create/delete/action form glue for the VM page (TC-9b). The
/// write procedures (`vm/create`, `vm/delete`, `vm/action`) already exist.
fn vm_script() -> String {
    format!(
        r#"{}
function vmForm(id, url, okText, failText, args) {{
  document.getElementById(id).addEventListener('submit', async (event) => {{
    event.preventDefault();
    const token = localStorage.getItem('poolai_token') || '';
    const status = document.getElementById(id + '-status');
    try {{
      const response = await fetch(url, {{
        method: 'POST',
        headers: {{
          'content-type': 'application/json',
          'authorization': token ? 'Bearer ' + token : '',
        }},
        body: JSON.stringify(args()),
      }});
      status.textContent = response.ok ? okText : failText + ' (' + response.status + ').';
    }} catch (error) {{
      status.textContent = 'fetch error: ' + error;
    }}
  }});
}}
vmForm('vm-create', '/api/topcoat/vm/create', 'VM create requested.', 'Create failed', () => [
  document.getElementById('vm-name').value.trim(),
  document.getElementById('vm-isolation').value,
]);
vmForm('vm-delete', '/api/topcoat/vm/delete', 'VM delete requested.', 'Delete failed', () => [
  document.getElementById('vm-delete-id').value.trim(),
]);
vmForm('vm-action', '/api/topcoat/vm/action', 'VM action requested.', 'Action failed', () => [
  document.getElementById('vm-action-id').value.trim(),
  document.getElementById('vm-action-op').value,
]);
"#,
        poll_script(&[("data", "/api/v1/vm/instances")])
    )
}

#[page("/ui/vm")]
async fn vm_page(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("VM Instances")</title></head>
            <body>
                <div id="data"></div>
                <form id="vm-create">
                    <h2>("Create VM instance")</h2>
                    <input id="vm-name" placeholder="name" required="required">
                    <select id="vm-isolation">
                        <option value="ProcessSandbox">"ProcessSandbox"</option>
                        <option value="HardwareVm">"HardwareVm"</option>
                    </select>
                    <button type="submit">("Create")</button>
                    <p id="vm-create-status" role="status"></p>
                </form>
                <form id="vm-delete">
                    <h2>("Delete VM instance")</h2>
                    <input id="vm-delete-id" placeholder="instance id (uuid)" required="required">
                    <button type="submit">("Delete")</button>
                    <p id="vm-delete-status" role="status"></p>
                </form>
                <form id="vm-action">
                    <h2>("VM action")</h2>
                    <input id="vm-action-id" placeholder="instance id (uuid)" required="required">
                    <select id="vm-action-op">
                        <option value="start">"start"</option>
                        <option value="stop">"stop"</option>
                        <option value="restart">"restart"</option>
                    </select>
                    <button type="submit">("Run")</button>
                    <p id="vm-action-status" role="status"></p>
                </form>
                <script>(vm_script())</script>
            </body>
        </html>
    })
}

/// Polling + create/delete form glue for the RAID artifacts page (TC-9b).
fn raid_script() -> String {
    format!(
        r#"{}
function raidForm(id, url, okText, failText, args) {{
  document.getElementById(id).addEventListener('submit', async (event) => {{
    event.preventDefault();
    const token = localStorage.getItem('poolai_token') || '';
    const status = document.getElementById(id + '-status');
    try {{
      const response = await fetch(url, {{
        method: 'POST',
        headers: {{
          'content-type': 'application/json',
          'authorization': token ? 'Bearer ' + token : '',
        }},
        body: JSON.stringify(args()),
      }});
      status.textContent = response.ok ? okText : failText + ' (' + response.status + ').';
    }} catch (error) {{
      status.textContent = 'fetch error: ' + error;
    }}
  }});
}}
raidForm('raid-create', '/api/topcoat/raid/artifact/create', 'Artifact stored.', 'Create failed', () => [
  document.getElementById('raid-name').value.trim(),
  document.getElementById('raid-data').value.trim(),
]);
raidForm('raid-delete', '/api/topcoat/raid/artifact/delete', 'Artifact deleted.', 'Delete failed', () => [
  document.getElementById('raid-delete-id').value.trim(),
]);
"#,
        poll_script(&[("data", "/api/v1/raid/artifacts")])
    )
}

#[page("/ui/raid")]
async fn raid(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("RAID Artifacts")</title></head>
            <body>
                <div id="data"></div>
                <form id="raid-create">
                    <h2>("Store artifact")</h2>
                    <input id="raid-name" placeholder="name" required="required">
                    <textarea id="raid-data" placeholder="base64 data" required="required"></textarea>
                    <button type="submit">("Store")</button>
                    <p id="raid-create-status" role="status"></p>
                </form>
                <form id="raid-delete">
                    <h2>("Delete artifact")</h2>
                    <input id="raid-delete-id" placeholder="artifact id (uuid)" required="required">
                    <button type="submit">("Delete")</button>
                    <p id="raid-delete-status" role="status"></p>
                </form>
                <script>(raid_script())</script>
            </body>
        </html>
    })
}

/// Static help page (TC-9b): the same onboarding pointers as the legacy
/// `/ui/help`, linking to the Topcoat pages (unmigrated targets fall through
/// to the axum app).
#[page("/ui/help")]
async fn help(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Help")</title></head>
            <body>
                <h1>("Help")</h1>
                <h2>("Getting started")</h2>
                <p>"PoolAI is a local-first grid/router. Start read-only, then connect workers."</p>
                <h3>("First run in 3 steps")</h3>
                <ol>
                    <li><a href="/ui/status">"Check status"</a>" - is the server up? "<code>"/api/v1/status"</code></li>
                    <li><a href="/ui/workers">"Connect a worker"</a>" - register or inspect workers"</li>
                    <li><a href="/ui/libs">"Register libraries"</a>" - models and weights"</li>
                </ol>
                <h3>("Pages")</h3>
                <ul>
                    <li><a href="/ui/status">"Status"</a>" - is PoolAI running?"</li>
                    <li><a href="/ui/health">"Health"</a>" - database / memory / workers / GPU checks"</li>
                    <li><a href="/ui/metrics">"Metrics"</a>" - system metrics"</li>
                    <li><a href="/ui/workers">"Workers"</a>" - worker management"</li>
                    <li><a href="/ui/libs">"Libs"</a>" - library management"</li>
                    <li><a href="/ui/vm">"VM"</a>" - VM instance management"</li>
                    <li><a href="/ui/raid">"RAID"</a>" - RAID artifact management"</li>
                    <li><a href="/ui/jobs">"Jobs"</a>" - job layer status"</li>
                    <li><a href="/ui/memory">"Memory"</a>" - memory shards"</li>
                    <li><a href="/ui/discovery">"Discovery"</a>" - peers + virtual nodes"</li>
                    <li><a href="/ui/rewards">"Rewards"</a>" - reward statistics"</li>
                    <li><a href="/ui/ops">"Ops"</a>" - ratio96 operations wire"</li>
                    <li><a href="/ui/instances">"Instances"</a>" - model instances"</li>
                    <li><a href="/ui/topology">"Topology"</a>" - node resources"</li>
                    <li><a href="/ui/grid">"Grid"</a>" - read-only grid metrics"</li>
                </ul>
                <p>"Write operations require authentication with an appropriate role. See "<a href="/ui/auth">"Login"</a>" if actions are disabled."</p>
            </body>
        </html>
    })
}

/// Polling + create/delete form glue for the admin workers page (TC-9b).
fn admin_workers_script() -> String {
    format!(
        r#"{}
document.getElementById('aw-create').addEventListener('submit', async (event) => {{
  event.preventDefault();
  const status = document.getElementById('aw-create-status');
  const token = localStorage.getItem('poolai_token') || '';
  const payload = {{
    worker_id: document.getElementById('aw-worker-id').value.trim(),
    max_concurrent_requests: parseInt(document.getElementById('aw-max-concurrent').value, 10) || 10,
    request_timeout_ms: parseInt(document.getElementById('aw-timeout').value, 10) || 5000,
  }};
  try {{
    const response = await fetch('/api/topcoat/workers/create', {{
      method: 'POST',
      headers: {{
        'content-type': 'application/json',
        'authorization': token ? 'Bearer ' + token : '',
      }},
      body: JSON.stringify([JSON.stringify(payload)]),
    }});
    status.textContent = response.ok ? 'Worker created.' : 'Create failed (' + response.status + ').';
  }} catch (error) {{
    status.textContent = 'fetch error: ' + error;
  }}
}});
document.getElementById('aw-delete').addEventListener('submit', async (event) => {{
  event.preventDefault();
  const status = document.getElementById('aw-delete-status');
  const token = localStorage.getItem('poolai_token') || '';
  const id = document.getElementById('aw-delete-id').value.trim();
  try {{
    const response = await fetch('/api/topcoat/workers/delete', {{
      method: 'POST',
      headers: {{
        'content-type': 'application/json',
        'authorization': token ? 'Bearer ' + token : '',
      }},
      body: JSON.stringify([id]),
    }});
    status.textContent = response.ok ? 'Worker deleted.' : 'Delete failed (' + response.status + ').';
  }} catch (error) {{
    status.textContent = 'fetch error: ' + error;
  }}
}});
"#,
        poll_script(&[
            ("data", "/api/v1/workers"),
            ("data2", "/api/v1/discovery/virtual-nodes")
        ])
    )
}

#[page("/admin/workers")]
async fn admin_workers(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Worker Management")</title></head>
            <body>
                <h1>("Worker Management")</h1>
                <h2>("Workers")</h2>
                <div id="data"></div>
                <form id="aw-create">
                    <h3>("Create worker")</h3>
                    <input id="aw-worker-id" placeholder="worker_id (alphanumeric, - and _)" required="required">
                    <input id="aw-max-concurrent" placeholder="max_concurrent_requests (default 10)">
                    <input id="aw-timeout" placeholder="request_timeout_ms (default 5000)">
                    <button type="submit">("Create")</button>
                    <p id="aw-create-status" role="status"></p>
                </form>
                <form id="aw-delete">
                    <h3>("Delete worker")</h3>
                    <input id="aw-delete-id" placeholder="worker_id" required="required">
                    <button type="submit">("Delete")</button>
                    <p id="aw-delete-status" role="status"></p>
                </form>
                <h2>("Galaxy virtual nodes")</h2>
                <div id="data2"></div>
                <script>(admin_workers_script())</script>
            </body>
        </html>
    })
}

/// Model instances glue (TC-9b D2 reference): table with row actions
/// (View/Delete), create form through the guarded procedure, and placement
/// preview.
fn admin_instances_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function instancesSetStatus(text) {
  const status = document.getElementById('instances-status');
  if (status) status.textContent = text;
}
function instancesRender(data) {
  const el = document.getElementById('data');
  if (!el) return;
  el.innerHTML = '';
  const list = (data && data.instances) || [];
  if (!list.length) {
    el.appendChild(wireCell('p', 'No instances found'));
    return;
  }
  const table = document.createElement('table');
  const head = document.createElement('thead');
  const headRow = document.createElement('tr');
  ['Instance ID', 'Model ID', 'Status', 'Strategy', 'Nodes', 'Created', 'Actions'].forEach((label) => {
    headRow.appendChild(wireCell('th', label));
  });
  head.appendChild(headRow);
  table.appendChild(head);
  const body = document.createElement('tbody');
  list.forEach((item) => {
    const tr = document.createElement('tr');
    const placement = item.placement || {};
    const cells = [
      item.instance_id,
      item.model_id,
      item.status,
      placement.strategy,
      Array.isArray(placement.node_ids) ? placement.node_ids.join(', ') : '',
      item.created_at,
    ];
    cells.forEach((value) => {
      tr.appendChild(wireCell('td', value === null || value === undefined ? '' : String(value)));
    });
    const actions = document.createElement('td');
    const view = document.createElement('button');
    view.type = 'button';
    view.textContent = 'View';
    view.setAttribute('data-instance-view', item.instance_id || '');
    actions.appendChild(view);
    const del = document.createElement('button');
    del.type = 'button';
    del.textContent = 'Delete';
    del.setAttribute('data-instance-delete', item.instance_id || '');
    actions.appendChild(del);
    tr.appendChild(actions);
    body.appendChild(tr);
  });
  table.appendChild(body);
  el.appendChild(table);
}
async function instancesLoad() {
  try {
    const response = await fetch('/api/v1/instance', { credentials: 'same-origin', headers: wireHeaders() });
    const text = await response.text();
    if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
    instancesRender(JSON.parse(text));
  } catch (error) {
    const el = document.getElementById('data');
    if (el) {
      el.innerHTML = '';
      const pre = document.createElement('pre');
      pre.textContent = 'fetch error: ' + error;
      el.appendChild(pre);
    }
  }
}
async function instancesView(id) {
  const details = document.getElementById('instance-details');
  try {
    const response = await fetch('/api/v1/instance/' + encodeURIComponent(id), { credentials: 'same-origin', headers: wireHeaders() });
    const text = await response.text();
    if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
    let parsed;
    try { parsed = JSON.parse(text); } catch (_) { parsed = text; }
    if (details) {
      wireRenderTable(details, parsed);
      details.setAttribute('data-instance-id', id);
    }
  } catch (error) {
    if (details) details.textContent = 'view error: ' + error;
  }
}
async function instancesDelete(id) {
  if (!window.confirm('Delete instance ' + id + '?')) return;
  const token = localStorage.getItem('poolai_token') || '';
  try {
    const response = await fetch('/api/topcoat/instances/delete', {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'authorization': token ? 'Bearer ' + token : '' },
      body: JSON.stringify([id]),
    });
    const text = await response.text();
    instancesSetStatus(response.ok ? 'Instance deleted: ' + id : 'Delete failed (' + response.status + '): ' + text);
    if (response.ok) instancesLoad();
  } catch (error) {
    instancesSetStatus('Delete failed: ' + error);
  }
}
document.getElementById('data').addEventListener('click', (event) => {
  const target = event.target;
  if (!target || typeof target.getAttribute !== 'function') return;
  const viewId = target.getAttribute('data-instance-view');
  const deleteId = target.getAttribute('data-instance-delete');
  if (viewId) instancesView(viewId);
  if (deleteId) instancesDelete(deleteId);
});
document.getElementById('instance-create-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const status = document.getElementById('instance-create-status');
  const modelId = document.getElementById('instance-model-id').value.trim();
  const placementText = document.getElementById('instance-placement').value;
  if (!modelId) {
    status.textContent = 'Model ID required.';
    return;
  }
  let placement;
  try {
    placement = JSON.parse(placementText);
  } catch (error) {
    status.textContent = 'Invalid placement JSON: ' + error;
    return;
  }
  const instance = Object.assign({}, placement || {}, { model_id: modelId });
  const token = localStorage.getItem('poolai_token') || '';
  try {
    const response = await fetch('/api/topcoat/instances/create', {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'authorization': token ? 'Bearer ' + token : '' },
      body: JSON.stringify([JSON.stringify({ instance: instance })]),
    });
    const text = await response.text();
    status.textContent = response.ok ? 'Instance created: ' + text : 'Create failed (' + response.status + '): ' + text;
    if (response.ok) instancesLoad();
  } catch (error) {
    status.textContent = 'Create failed: ' + error;
  }
});
document.getElementById('instance-preview-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const el = document.getElementById('placement-previews');
  const modelId = document.getElementById('preview-model-id').value.trim();
  if (!modelId) {
    el.textContent = 'Model ID required.';
    return;
  }
  try {
    const response = await fetch('/api/v1/instance/previews?model_id=' + encodeURIComponent(modelId), { credentials: 'same-origin', headers: wireHeaders() });
    const text = await response.text();
    if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
    const data = JSON.parse(text);
    const previews = (data && data.previews) || [];
    if (!previews.length) {
      el.textContent = 'No placement options available';
      return;
    }
    wireRenderTable(el, previews);
  } catch (error) {
    el.textContent = 'preview error: ' + error;
  }
});
document.getElementById('instance-placement').value = '{"strategy": "Single", "node_ids": ["local"]}';
instancesLoad();
setInterval(instancesLoad, 15000);
"#,
    );
    script
}

/// Admin model instances (TC-9b D2 reference): the legacy instance table
/// with row actions, create form, placement preview and details pane.
#[page("/admin/instances")]
async fn admin_instances(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Model Instances")</title></head>
            <body>
                <h1>("Model Instances")</h1>
                <p>("Manage AI model instances, placement, and lifecycle.")</p>
                <section>
                    <h2>("Instances")</h2>
                    <div id="data"></div>
                    <p id="instances-status" role="status"></p>
                </section>
                <section>
                    <h2>("Instance details")</h2>
                    <div id="instance-details"></div>
                </section>
                <section>
                    <h2>("Create instance")</h2>
                    <form id="instance-create-form">
                        <label for="instance-model-id">("Model ID")</label>
                        <input id="instance-model-id" type="text" required="required" autocomplete="off">
                        <label for="instance-placement">("Placement (JSON)")</label>
                        <textarea id="instance-placement" rows="5" required="required"></textarea>
                        <button type="submit">("Create")</button>
                        <p id="instance-create-status" role="status"></p>
                    </form>
                </section>
                <section>
                    <h2>("Placement preview")</h2>
                    <form id="instance-preview-form">
                        <label for="preview-model-id">("Model ID")</label>
                        <input id="preview-model-id" type="text" autocomplete="off">
                        <button type="submit">("Preview placement")</button>
                    </form>
                    <div id="placement-previews"></div>
                </section>
                <script>(admin_instances_script())</script>
            </body>
        </html>
    })
}

/// Polling glue for the admin dashboard (TC-9b): every card loads its JSON
/// wire with the same Bearer token the legacy `fetchJson` sent, then refreshes.
fn admin_dashboard_script() -> String {
    r#"
function dashLoad(id, url) {
  const el = document.getElementById(id);
  if (!el) return;
  const token = localStorage.getItem('poolai_token') || '';
  fetch(url, {
    credentials: 'same-origin',
    headers: token ? { authorization: 'Bearer ' + token } : {},
  })
    .then(async (response) => {
      const text = await response.text();
      let body = text;
      try { body = JSON.stringify(JSON.parse(text), null, 2); } catch (_) {}
      const pre = document.createElement('pre');
      pre.textContent = response.ok ? body : 'HTTP ' + response.status + ': ' + body;
      el.innerHTML = '';
      el.appendChild(pre);
    })
    .catch((error) => { el.textContent = 'fetch error: ' + error; });
}
function dashMetricsUrl() {
  const end = new Date().toISOString();
  const start = new Date(Date.now() - 60 * 60 * 1000).toISOString();
  return '/api/enterprise/monitoring/metrics?start_time=' + encodeURIComponent(start) +
    '&end_time=' + encodeURIComponent(end) + '&limit=60';
}
function dashRefreshAll() {
  dashLoad('data', '/api/v1/admin/overview');
  dashLoad('quick-stats', '/api/v1/admin/overview');
  dashLoad('active-alerts', '/api/enterprise/monitoring/alerts?acknowledged=false&limit=5');
  dashLoad('recent-activity', '/api/enterprise/audit/events?limit=10');
  dashLoad('metrics-chart', dashMetricsUrl());
  dashLoad('ratio96-store-badge', '/api/v1/ops/ratio96');
  dashLoad('gpu-limits-store-badge', '/api/v1/gpu-limits');
  dashLoad('gpu-limits-migration-badge', '/api/v1/debug/ui-migration');
}
dashRefreshAll();
setInterval(dashRefreshAll, 30000);
"#
    .to_string()
}

/// Admin dashboard (TC-9b): the legacy `/ui/admin` landing page's read-only
/// wires - overview, quick stats, alerts, recent activity, metrics, and the
/// ratio96 / GPU-limits store badges.
#[page("/admin")]
async fn admin_dashboard(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Admin Dashboard")</title></head>
            <body>
                <h1>("Admin Dashboard")</h1>
                <div>
                    <h2>("System Overview")</h2>
                    <div id="data"></div>
                </div>
                <div>
                    <h2>("Quick Stats")</h2>
                    <div id="quick-stats"></div>
                </div>
                <div>
                    <h2>("Active Alerts")</h2>
                    <div id="active-alerts"></div>
                </div>
                <div>
                    <h2>("Recent Activity")</h2>
                    <div id="recent-activity"></div>
                </div>
                <div>
                    <h2>("Metrics Overview (Last Hour)")</h2>
                    <div id="metrics-chart"></div>
                </div>
                <div>
                    <h2>("Rust Ratio (Phase F)")</h2>
                    <div id="ratio96-store-badge"></div>
                </div>
                <div>
                    <h2>("GPU Limits (Phase H)")</h2>
                    <div id="gpu-limits-store-badge"></div>
                </div>
                <div>
                    <h2>("GPU Limits Migration (Phase H)")</h2>
                    <div id="gpu-limits-migration-badge"></div>
                </div>
                <script>(admin_dashboard_script())</script>
            </body>
        </html>
    })
}

/// Query glue for the audit logs page (TC-9b): the event list honours the
/// same level/date filters as the legacy viewer, and the store badge reads
/// the audit persistence wire. Both use the legacy Bearer token.
fn admin_audit_script() -> String {
    r#"
function auditLoad(id, url) {
  const el = document.getElementById(id);
  if (!el) return;
  const token = localStorage.getItem('poolai_token') || '';
  fetch(url, {
    credentials: 'same-origin',
    headers: token ? { authorization: 'Bearer ' + token } : {},
  })
    .then(async (response) => {
      const text = await response.text();
      let body = text;
      try { body = JSON.stringify(JSON.parse(text), null, 2); } catch (_) {}
      const pre = document.createElement('pre');
      pre.textContent = response.ok ? body : 'HTTP ' + response.status + ': ' + body;
      el.innerHTML = '';
      el.appendChild(pre);
    })
    .catch((error) => { el.textContent = 'fetch error: ' + error; });
}
function auditQuery() {
  const params = new URLSearchParams();
  const level = document.getElementById('audit-level').value;
  const startDate = document.getElementById('audit-start-date').value;
  const endDate = document.getElementById('audit-end-date').value;
  if (level) params.append('min_level', level);
  if (startDate) params.append('start_time', startDate + 'T00:00:00Z');
  if (endDate) params.append('end_time', endDate + 'T23:59:59Z');
  params.append('limit', '100');
  auditLoad('data', '/api/enterprise/audit/events?' + params.toString());
}
document.getElementById('audit-query').addEventListener('click', auditQuery);
document.getElementById('audit-refresh').addEventListener('click', () => {
  auditLoad('audit-store-badge', '/api/enterprise/audit/store');
  auditQuery();
});
auditLoad('audit-store-badge', '/api/enterprise/audit/store');
auditQuery();
"#
    .to_string()
}

/// Audit logs viewer (TC-9b): event list with level/date filters and the
/// audit-store badge from the legacy `/ui/admin/audit` page.
#[page("/admin/audit")]
async fn admin_audit(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Audit Logs")</title></head>
            <body>
                <h1>("Audit Logs")</h1>
                <h2>("Audit Events")</h2>
                <div id="audit-store-badge"></div>
                <div>
                    <label for="audit-level">("Level")</label>
                    <select id="audit-level">
                        <option value="">("All Levels")</option>
                        <option value="Info">("Info")</option>
                        <option value="Warning">("Warning")</option>
                        <option value="Error">("Error")</option>
                        <option value="Critical">("Critical")</option>
                    </select>
                    <label for="audit-start-date">("Start date")</label>
                    <input type="date" id="audit-start-date">
                    <label for="audit-end-date">("End date")</label>
                    <input type="date" id="audit-end-date">
                    <button type="button" id="audit-query">("Query")</button>
                    <button type="button" id="audit-refresh">("Refresh")</button>
                </div>
                <div id="data"></div>
                <script>(admin_audit_script())</script>
            </body>
        </html>
    })
}

/// List/CRUD glue for the tenant management page (TC-9b): the list and store
/// badge are read-only wires, create/edit/delete go through the guarded
/// procedures, and the usage/quota probes hit the same unauthenticated axum
/// endpoints the legacy page used.
#[cfg(feature = "enterprise")]
fn admin_tenants_script() -> String {
    r#"
function tenantToken() { return localStorage.getItem('poolai_token') || ''; }
function tenantHeaders(extra) {
  const headers = extra || {};
  const token = tenantToken();
  if (token) headers.authorization = 'Bearer ' + token;
  return headers;
}
function tenantShow(id, text) {
  const el = document.getElementById(id);
  if (el) el.textContent = text;
}
async function tenantFetch(id, url, options) {
  const opts = options || { credentials: 'same-origin', headers: tenantHeaders() };
  try {
    const response = await fetch(url, opts);
    const text = await response.text();
    if (id) tenantShow(id, response.ok ? text : 'HTTP ' + response.status + ': ' + text);
    return { ok: response.ok, text };
  } catch (error) {
    if (id) tenantShow(id, 'fetch error: ' + error);
    return { ok: false, text: String(error) };
  }
}
async function loadTenantStore() {
  await tenantFetch('tenant-store-badge', '/api/enterprise/tenants/store');
}
function tenantNumber(prefix, field) {
  const raw = document.getElementById(prefix + field).value;
  if (raw === '') return null;
  const parsed = parseInt(raw, 10);
  return Number.isNaN(parsed) ? null : parsed;
}
function tenantConfigFrom(prefix) {
  const config = {};
  [['max-workers', 'max_workers'],
   ['max-memory', 'max_memory_mb'],
   ['max-cpu', 'max_cpu_cores'],
   ['max-storage', 'max_storage_mb'],
   ['max-vm', 'max_vm_instances']].forEach(([field, key]) => {
    const value = tenantNumber(prefix, field);
    if (value !== null) config[key] = value;
  });
  config.active = document.getElementById(prefix + 'active').checked;
  return config;
}
function tenantCell(row, value) {
  const cell = document.createElement('td');
  cell.textContent = value == null ? '' : String(value);
  row.appendChild(cell);
}
function renderTenants(tenants) {
  const container = document.getElementById('data');
  if (!container) return;
  container.innerHTML = '';
  if (!tenants.length) { container.textContent = 'No tenants found'; return; }
  const table = document.createElement('table');
  const head = document.createElement('tr');
  ['Name', 'ID', 'Status', 'Resources', 'Actions'].forEach((label) => {
    const th = document.createElement('th');
    th.textContent = label;
    head.appendChild(th);
  });
  table.appendChild(head);
  tenants.forEach((tenant) => {
    const config = tenant.config || {};
    const usage = tenant.usage || {};
    const row = document.createElement('tr');
    tenantCell(row, tenant.name);
    tenantCell(row, tenant.id);
    tenantCell(row, config.active ? 'Active' : 'Inactive');
    tenantCell(row, 'Workers: ' + (usage.workers || 0) + '/' + (config.max_workers || '∞') +
      ', Memory: ' + (usage.memory_mb || 0) + 'MB/' + (config.max_memory_mb || '∞') + 'MB');
    const actions = document.createElement('td');
    [['edit', 'Edit'], ['usage', 'Usage'], ['quota', 'Quota'], ['delete', 'Delete']].forEach(([action, label]) => {
      const button = document.createElement('button');
      button.type = 'button';
      button.textContent = label;
      button.dataset.action = action;
      button.dataset.id = tenant.id;
      actions.appendChild(button);
    });
    row.appendChild(actions);
    table.appendChild(row);
  });
  container.appendChild(table);
}
async function loadTenants() {
  const container = document.getElementById('data');
  if (!container) return;
  try {
    const response = await fetch('/api/enterprise/tenants', { credentials: 'same-origin', headers: tenantHeaders() });
    const text = await response.text();
    if (!response.ok) { container.textContent = 'HTTP ' + response.status + ': ' + text; return; }
    const tenants = JSON.parse(text);
    renderTenants(Array.isArray(tenants) ? tenants : []);
  } catch (error) {
    container.textContent = 'fetch error: ' + error;
  }
}
async function loadTenant(id) {
  const result = await tenantFetch('tenant-edit-status', '/api/enterprise/tenants/' + encodeURIComponent(id));
  if (!result.ok) return;
  try {
    const tenant = JSON.parse(result.text);
    const config = tenant.config || {};
    document.getElementById('tenant-edit-id').value = tenant.id || '';
    ['max-workers', 'max-memory', 'max-cpu', 'max-storage', 'max-vm'].forEach((field) => {
      const key = { 'max-workers': 'max_workers', 'max-memory': 'max_memory_mb', 'max-cpu': 'max_cpu_cores', 'max-storage': 'max_storage_mb', 'max-vm': 'max_vm_instances' }[field];
      document.getElementById('tenant-edit-' + field).value = config[key] == null ? '' : config[key];
    });
    document.getElementById('tenant-edit-active').checked = !!config.active;
  } catch (error) {
    tenantShow('tenant-edit-status', 'tenant JSON: ' + error);
  }
}
async function probeTenantUsage(id) {
  await tenantFetch('tenant-probe-status', '/api/enterprise/tenants/' + encodeURIComponent(id) + '/usage');
}
async function probeTenantQuota(id) {
  await tenantFetch('tenant-probe-status', '/api/enterprise/tenants/' + encodeURIComponent(id) + '/quota', {
    method: 'POST',
    headers: tenantHeaders({ 'content-type': 'application/json' }),
    body: JSON.stringify({ workers: 1, memory_mb: 1, cpu_cores: 1 }),
  });
}
async function tenantProcedure(url, args, statusId) {
  const response = await fetch(url, {
    method: 'POST',
    headers: tenantHeaders({ 'content-type': 'application/json' }),
    body: JSON.stringify(args),
  });
  const text = await response.text();
  tenantShow(statusId, response.ok ? 'ok: ' + text : 'HTTP ' + response.status + ': ' + text);
  if (response.ok) loadTenants();
}
document.getElementById('data').addEventListener('click', (event) => {
  const button = event.target.closest('button[data-action]');
  if (!button) return;
  const id = button.dataset.id;
  const action = button.dataset.action;
  if (action === 'edit') loadTenant(id);
  else if (action === 'usage') probeTenantUsage(id);
  else if (action === 'quota') probeTenantQuota(id);
  else if (action === 'delete' && confirm('Delete tenant ' + id + '? This cannot be undone.')) {
    tenantProcedure('/api/topcoat/tenants/delete', [id], 'tenant-probe-status');
  }
});
document.getElementById('tenant-create-form').addEventListener('submit', (event) => {
  event.preventDefault();
  const payload = {
    name: document.getElementById('tenant-create-name').value.trim(),
    config: tenantConfigFrom('tenant-create-'),
  };
  tenantProcedure('/api/topcoat/tenants/create', [JSON.stringify(payload)], 'tenant-create-status');
});
document.getElementById('tenant-edit-load').addEventListener('click', () => {
  const id = document.getElementById('tenant-edit-id').value.trim();
  if (id) loadTenant(id);
});
document.getElementById('tenant-edit-form').addEventListener('submit', (event) => {
  event.preventDefault();
  const id = document.getElementById('tenant-edit-id').value.trim();
  const payload = { config: tenantConfigFrom('tenant-edit-') };
  tenantProcedure('/api/topcoat/tenants/update', [id, JSON.stringify(payload)], 'tenant-edit-status');
});
loadTenantStore();
loadTenants();
setInterval(loadTenants, 30000);
"#
    .to_string()
}

/// Tenant management (TC-9b): the legacy `/ui/admin/tenants` page's list,
/// store badge, create/edit/delete forms and usage/quota probes.
///
/// Only compiled with the `enterprise` feature, like the legacy route.
#[cfg(feature = "enterprise")]
#[page("/admin/tenants")]
async fn admin_tenants(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Tenant Management")</title></head>
            <body>
                <h1>("Tenant Management")</h1>
                <h2>("Tenants")</h2>
                <div id="tenant-store-badge"></div>
                <div id="data"></div>
                <h2>("Create tenant")</h2>
                <form id="tenant-create-form">
                    <input id="tenant-create-name" placeholder="tenant name" required="required">
                    <input id="tenant-create-max-workers" type="number" min="0" placeholder="max workers">
                    <input id="tenant-create-max-memory" type="number" min="0" placeholder="max memory (MB)">
                    <input id="tenant-create-max-cpu" type="number" min="0" placeholder="max CPU cores">
                    <input id="tenant-create-max-storage" type="number" min="0" placeholder="max storage (MB)">
                    <input id="tenant-create-max-vm" type="number" min="0" placeholder="max VM instances">
                    <label><input id="tenant-create-active" type="checkbox">("Active")</label>
                    <button type="submit">("Create")</button>
                    <p id="tenant-create-status" role="status"></p>
                </form>
                <h2>("Edit tenant")</h2>
                <form id="tenant-edit-form">
                    <input id="tenant-edit-id" placeholder="tenant id (UUID)" required="required">
                    <button type="button" id="tenant-edit-load">("Load")</button>
                    <input id="tenant-edit-max-workers" type="number" min="0" placeholder="max workers">
                    <input id="tenant-edit-max-memory" type="number" min="0" placeholder="max memory (MB)">
                    <input id="tenant-edit-max-cpu" type="number" min="0" placeholder="max CPU cores">
                    <input id="tenant-edit-max-storage" type="number" min="0" placeholder="max storage (MB)">
                    <input id="tenant-edit-max-vm" type="number" min="0" placeholder="max VM instances">
                    <label><input id="tenant-edit-active" type="checkbox">("Active")</label>
                    <button type="submit">("Update")</button>
                    <p id="tenant-edit-status" role="status"></p>
                </form>
                <p id="tenant-probe-status" role="status"></p>
                <script>(admin_tenants_script())</script>
            </body>
        </html>
    })
}

/// Polling glue for the AI/ML page (TC-9b): only when the `ml` feature is
/// compiled in; otherwise the page states the API is not mounted and calls
/// nothing, exactly like the legacy page.
#[cfg(feature = "enterprise")]
fn ai_ml_script() -> String {
    if !cfg!(feature = "ml") {
        return String::new();
    }
    r#"
const aiMlSections = [
  ['Status', '/api/enterprise/ai-ml/status'],
  ['Optimization', '/api/enterprise/ai-ml/optimization'],
  ['AutoML', '/api/enterprise/ai-ml/automl'],
  ['Federated', '/api/enterprise/ai-ml/federated'],
  ['Pipelines', '/api/enterprise/ai-ml/pipeline'],
];
function aiMlRender() {
  const root = document.getElementById('data');
  if (!root) return;
  root.innerHTML = '';
  aiMlSections.forEach(([title, url]) => {
    const heading = document.createElement('h2');
    heading.textContent = title;
    const block = document.createElement('div');
    block.dataset.url = url;
    root.appendChild(heading);
    root.appendChild(block);
  });
  aiMlLoad();
}
async function aiMlLoad() {
  const token = localStorage.getItem('poolai_token') || '';
  const headers = token ? { authorization: 'Bearer ' + token } : {};
  document.querySelectorAll('#data div[data-url]').forEach(async (block) => {
    try {
      const response = await fetch(block.dataset.url, { credentials: 'same-origin', headers });
      const text = await response.text();
      block.textContent = response.ok ? text : 'HTTP ' + response.status + ': ' + text;
    } catch (error) {
      block.textContent = 'fetch error: ' + error;
    }
  });
}
aiMlRender();
setInterval(aiMlLoad, 15000);
"#
    .to_string()
}

/// AI/ML management (TC-9b): honest about the feature state, like the legacy
/// page - the API is mounted only with `enterprise` + `ml`.
#[cfg(feature = "enterprise")]
#[page("/admin/ai-ml")]
async fn admin_ai_ml(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let hint = if cfg!(feature = "ml") {
        "Live from /api/enterprise/ai-ml (enterprise + ml build)."
    } else {
        "This build does not include the ml feature, so the AI/ML API is not mounted. Nothing is shown as live."
    };
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("AI / ML")</title></head>
            <body>
                <h1>("AI / ML")</h1>
                <p>(hint)</p>
                <div id="data"></div>
                <script>(ai_ml_script())</script>
            </body>
        </html>
    })
}

/// Telegram seats snapshot (TC-9b): the legacy read-only coordinator wire.
#[cfg(feature = "enterprise")]
#[page("/admin/telegram-seats")]
async fn admin_telegram_seats(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Telegram seats")</title></head>
            <body>
                <h1>("Telegram seats")</h1>
                <p>("Read-only coordinator seat snapshot (Galaxy §3.1, PH-S505).")</p>
                <div id="data"></div>
                <script>(wires_script(&[("data", "/api/v1/grid/telegram-seats")], 10000))</script>
            </body>
        </html>
    })
}

/// Shared read-only wire renderer (TC-9b D1): Bearer headers, JSON fetch and
/// a safe table renderer. Arrays of objects render as a `<table>` (columns =
/// keys, cells via `textContent`), plain objects render as key/value rows,
/// everything else falls back to `<pre>`. No stylesheet dependencies and no
/// `innerHTML` from wire data.
fn wire_renderer_script() -> &'static str {
    r#"
function wireHeaders(extra) {
  const headers = extra || {};
  const token = localStorage.getItem('poolai_token') || '';
  if (token) headers.authorization = 'Bearer ' + token;
  return headers;
}
function wireCell(tag, text) {
  const el = document.createElement(tag);
  el.textContent = text;
  return el;
}
function wireValueText(value) {
  if (value === null || value === undefined) return '';
  if (typeof value === 'object') return JSON.stringify(value);
  return String(value);
}
function wireRenderTable(el, data) {
  el.innerHTML = '';
  if (Array.isArray(data)) {
    const rows = data.filter((item) => item && typeof item === 'object' && !Array.isArray(item));
    if (!rows.length) {
      if (!data.length) {
        el.appendChild(wireCell('p', 'no rows'));
        return;
      }
      const pre = document.createElement('pre');
      pre.textContent = JSON.stringify(data, null, 2);
      el.appendChild(pre);
      return;
    }
    const columns = [];
    rows.forEach((row) => {
      Object.keys(row).forEach((key) => {
        if (columns.indexOf(key) < 0) columns.push(key);
      });
    });
    const table = document.createElement('table');
    const head = document.createElement('thead');
    const headRow = document.createElement('tr');
    columns.forEach((key) => headRow.appendChild(wireCell('th', key)));
    head.appendChild(headRow);
    table.appendChild(head);
    const body = document.createElement('tbody');
    rows.forEach((row) => {
      const tr = document.createElement('tr');
      columns.forEach((key) => tr.appendChild(wireCell('td', wireValueText(row[key]))));
      body.appendChild(tr);
    });
    table.appendChild(body);
    el.appendChild(table);
    return;
  }
  if (data && typeof data === 'object') {
    const table = document.createElement('table');
    const body = document.createElement('tbody');
    Object.keys(data).forEach((key) => {
      const tr = document.createElement('tr');
      tr.appendChild(wireCell('th', key));
      tr.appendChild(wireCell('td', wireValueText(data[key])));
      body.appendChild(tr);
    });
    table.appendChild(body);
    el.appendChild(table);
    return;
  }
  const pre = document.createElement('pre');
  pre.textContent = JSON.stringify(data, null, 2);
  el.appendChild(pre);
}
async function wireLoadInto(id, url) {
  const el = document.getElementById(id);
  if (!el) return;
  try {
    const response = await fetch(url, { credentials: 'same-origin', headers: wireHeaders() });
    const text = await response.text();
    if (!response.ok) {
      const pre = document.createElement('pre');
      pre.textContent = 'HTTP ' + response.status + ': ' + text;
      el.innerHTML = '';
      el.appendChild(pre);
      return;
    }
    let parsed;
    try {
      parsed = JSON.parse(text);
    } catch (_) {
      const pre = document.createElement('pre');
      pre.textContent = text;
      el.innerHTML = '';
      el.appendChild(pre);
      return;
    }
    wireRenderTable(el, parsed);
  } catch (error) {
    el.textContent = 'fetch error: ' + error;
  }
}
"#
}

/// Read-only wire glue (TC-9b): every `(div id, url)` target is polled on an
/// interval with the legacy Bearer token.
#[cfg(feature = "enterprise")]
fn wires_script(targets: &[(&str, &str)], interval_ms: u32) -> String {
    let mut calls = String::new();
    for (id, url) in targets {
        calls.push_str(&format!("  wireLoadInto('{id}', '{url}');\n"));
    }
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function wireRefresh() {
__CALLS__
}
wireRefresh();
setInterval(wireRefresh, __INTERVAL_MS__);
"#,
    );
    script
        .replace("__CALLS__", &calls)
        .replace("__INTERVAL_MS__", &interval_ms.to_string())
}

/// Seed inventory snapshot (TC-9b): the legacy read-only coordinator stub.
#[cfg(feature = "enterprise")]
#[page("/admin/seed-inventory")]
async fn admin_seed_inventory(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Seed inventory")</title></head>
            <body>
                <h1>("Seed inventory")</h1>
                <p>("Read-only coordinator seed inventory stub (Galaxy §5.5, PH-S195).")</p>
                <div id="data"></div>
                <script>(wires_script(&[("data", "/api/v1/grid/seed-inventory")], 15000))</script>
            </body>
        </html>
    })
}

/// List + acknowledge glue for the security advisories page (TC-9b).
#[cfg(feature = "enterprise")]
fn admin_security_advisories_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function advLoad() {
  wireLoadInto('data', '/api/v1/admin/security-advisories');
}
document.getElementById('advisory-ack-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const status = document.getElementById('advisory-ack-status');
  const id = document.getElementById('advisory-ack-id').value.trim();
  try {
    const response = await fetch('/api/topcoat/advisories/acknowledge', {
      method: 'POST',
      headers: wireHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify([id]),
    });
    const text = await response.text();
    status.textContent = response.ok ? 'ok: ' + text : 'HTTP ' + response.status + ': ' + text;
    if (response.ok) advLoad();
  } catch (error) {
    status.textContent = 'fetch error: ' + error;
  }
});
advLoad();
setInterval(advLoad, 15000);
"#,
    );
    script
}

/// Shell + read wires for the legacy security management page (TC-9b D6a)
/// plus the OAuth2 write forms (TC-9b D6b): SSO/policy store badges and four
/// tabs (OAuth2, SAML, policies, secret rotation). SAML/policy writes and
/// secret rotate arrive in D6c..D6e.
#[cfg(feature = "enterprise")]
fn admin_security_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function securityRenderTable(rows, columns, emptyText, actions) {
  const el = document.getElementById('security-content');
  if (!el) return;
  el.innerHTML = '';
  const list = Array.isArray(rows) ? rows : [];
  if (!list.length) {
    el.appendChild(wireCell('p', emptyText));
    return;
  }
  const table = document.createElement('table');
  const head = document.createElement('thead');
  const headRow = document.createElement('tr');
  columns.forEach((col) => headRow.appendChild(wireCell('th', col.label)));
  if (actions) headRow.appendChild(wireCell('th', 'Actions'));
  head.appendChild(headRow);
  table.appendChild(head);
  const body = document.createElement('tbody');
  list.forEach((item) => {
    const tr = document.createElement('tr');
    columns.forEach((col) => {
      const value = col.value(item);
      tr.appendChild(wireCell('td', value === null || value === undefined ? '' : String(value)));
    });
    if (actions) {
      const td = document.createElement('td');
      actions(item).forEach((spec) => {
        const button = wireCell('button', spec.label);
        button.type = 'button';
        button.dataset.securityAction = spec.action;
        button.dataset.name = item.name || '';
        button.dataset.kind = item.kind || '';
        td.appendChild(button);
      });
      tr.appendChild(td);
    }
    body.appendChild(tr);
  });
  table.appendChild(body);
  el.appendChild(table);
}
function securityToolbar(buttons) {
  const el = document.getElementById('security-content');
  if (!el) return;
  const bar = document.createElement('div');
  buttons.forEach((spec) => {
    const button = wireCell('button', spec.label);
    button.type = 'button';
    button.dataset.securityAction = spec.action;
    bar.appendChild(button);
  });
  el.appendChild(bar);
}
function securityOAuth2(rows) {
  securityRenderTable(rows, [
    { label: 'Name', value: (p) => p.name || 'unknown' },
    { label: 'Client ID', value: (p) => (p.config || {}).client_id || 'N/A' },
    { label: 'Authorization URL', value: (p) => (p.config || {}).authorization_url || 'N/A' },
    { label: 'Status', value: (p) => p.enabled ? 'Enabled' : 'Disabled' },
  ], 'No OAuth2 providers registered', (p) => [
    { label: 'Edit', action: 'oauth2-edit' },
    { label: 'Delete', action: 'oauth2-delete' },
  ]);
  securityToolbar([
    { label: 'Refresh', action: 'oauth2-refresh' },
    { label: 'Register Provider', action: 'oauth2-create' },
  ]);
}
function securitySaml(rows) {
  securityRenderTable(rows, [
    { label: 'Name', value: (p) => p.name || 'unknown' },
    { label: 'Entity ID', value: (p) => (p.config || {}).entity_id || 'N/A' },
    { label: 'SSO URL', value: (p) => (p.config || {}).sso_url || 'N/A' },
    { label: 'Status', value: (p) => p.enabled ? 'Enabled' : 'Disabled' },
  ], 'No SAML providers registered', (p) => [
    { label: 'Edit', action: 'saml-edit' },
    { label: 'Delete', action: 'saml-delete' },
  ]);
  securityToolbar([
    { label: 'Refresh', action: 'saml-refresh' },
    { label: 'Register Provider', action: 'saml-create' },
  ]);
}
function securityPolicies(rows) {
  securityRenderTable(rows, [
    { label: 'Name', value: (p) => p.name || 'unknown' },
    { label: 'Description', value: (p) => p.description || '—' },
    { label: 'MFA Required', value: (p) => p.require_mfa ? 'Yes' : 'No' },
    { label: 'Session Timeout', value: (p) => (p.session_timeout || 0) + 's' },
    { label: 'Max Failed Attempts', value: (p) => p.max_failed_attempts || 0 },
  ], 'No security policies defined', (p) => [
    { label: 'Edit', action: 'policies-edit' },
    { label: 'Delete', action: 'policies-delete' },
  ]);
  securityToolbar([
    { label: 'Refresh', action: 'policies-refresh' },
    { label: 'Create Policy', action: 'policies-create' },
  ]);
}
function securityRotation(rows) {
  securityRenderTable(rows, [
    { label: 'Kind', value: (r) => r.kind || 'unknown' },
    { label: 'Configured', value: (r) => r.configured ? 'Yes' : 'No' },
    { label: 'Last Rotated', value: (r) => r.last_rotated_unix || 'Never' },
    { label: 'Rotation Count', value: (r) => r.rotation_count || 0 },
    { label: 'Grace Active', value: (r) => r.grace_active ? 'Yes' : 'No' },
    { label: 'Hooks', value: (r) => r.hook_count || 0 },
  ], 'No rotatable secrets registered', (r) => [
    { label: 'Rotate', action: 'rotation-rotate' },
  ]);
  securityToolbar([
    { label: 'Refresh', action: 'rotation-refresh' },
  ]);
}
async function securityFetchJson(url) {
  const response = await fetch(url, { credentials: 'same-origin', headers: wireHeaders() });
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  let parsed;
  try { parsed = JSON.parse(text); } catch (_) { parsed = text; }
  return parsed;
}
async function securityPost(url, args) {
  const response = await fetch(url, {
    method: 'POST',
    headers: wireHeaders({ 'content-type': 'application/json' }),
    body: JSON.stringify(args),
  });
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  return text;
}
async function securityLoadJson(url, render) {
  try {
    render(await securityFetchJson(url));
  } catch (error) {
    const el = document.getElementById('security-content');
    if (el) {
      el.innerHTML = '';
      const pre = document.createElement('pre');
      pre.textContent = 'fetch error: ' + error;
      el.appendChild(pre);
    }
  }
}
function securityOAuth2Form() { return document.getElementById('security-oauth2-form'); }
function securityOAuth2Hide() {
  const form = securityOAuth2Form();
  if (form) form.style.display = 'none';
}
function securityOAuth2Show(mode, provider) {
  const form = securityOAuth2Form();
  if (!form) return;
  document.getElementById('oauth2-mode').value = mode;
  const nameEl = document.getElementById('oauth2-name');
  nameEl.value = provider ? (provider.name || '') : '';
  nameEl.readOnly = mode === 'edit';
  const cfg = (provider && provider.config) || {};
  document.getElementById('oauth2-client-id').value = cfg.client_id || '';
  document.getElementById('oauth2-client-secret').value = cfg.client_secret || '';
  document.getElementById('oauth2-auth-url').value = cfg.authorization_url || '';
  document.getElementById('oauth2-token-url').value = cfg.token_url || '';
  document.getElementById('oauth2-redirect-uri').value = cfg.redirect_uri || '';
  document.getElementById('oauth2-scopes').value = (cfg.scopes || []).join(', ');
  document.getElementById('oauth2-enabled').checked = provider ? !!provider.enabled : true;
  document.getElementById('security-oauth2-status').textContent = '';
  form.style.display = 'block';
}
function securityParseMapping(text) {
  const mapping = {};
  (text || '').split('\n').forEach((line) => {
    const parts = line.split(':').map((s) => s.trim());
    if (parts.length === 2 && parts[0]) mapping[parts[0]] = parts[1];
  });
  return mapping;
}
function securityMappingText(mapping) {
  return Object.entries(mapping || {}).map(([k, v]) => k + ': ' + v).join('\n');
}
function securitySamlForm() { return document.getElementById('security-saml-form'); }
function securitySamlHide() {
  const form = securitySamlForm();
  if (form) form.style.display = 'none';
}
function securitySamlShow(mode, provider) {
  const form = securitySamlForm();
  if (!form) return;
  document.getElementById('saml-mode').value = mode;
  const nameEl = document.getElementById('saml-name');
  nameEl.value = provider ? (provider.name || '') : '';
  nameEl.readOnly = mode === 'edit';
  const cfg = (provider && provider.config) || {};
  document.getElementById('saml-entity-id').value = cfg.entity_id || '';
  document.getElementById('saml-sso-url').value = cfg.sso_url || '';
  document.getElementById('saml-slo-url').value = cfg.slo_url || '';
  document.getElementById('saml-certificate').value = cfg.certificate || '';
  document.getElementById('saml-attribute-mapping').value = securityMappingText(cfg.attribute_mapping);
  document.getElementById('saml-enabled').checked = provider ? !!provider.enabled : true;
  document.getElementById('security-saml-status').textContent = '';
  form.style.display = 'block';
}
function securityPolicyForm() { return document.getElementById('security-policy-form'); }
function securityPolicyHide() {
  const form = securityPolicyForm();
  if (form) form.style.display = 'none';
}
function securityPolicyShow(mode, policy) {
  const form = securityPolicyForm();
  if (!form) return;
  document.getElementById('policy-mode').value = mode;
  const nameEl = document.getElementById('policy-name');
  nameEl.value = policy ? (policy.name || '') : '';
  nameEl.readOnly = mode === 'edit';
  const p = policy || {};
  document.getElementById('policy-description').value = p.description || '';
  document.getElementById('policy-ip-ranges').value = (p.allowed_ip_ranges || []).join(', ');
  document.getElementById('policy-require-mfa').checked = !!p.require_mfa;
  document.getElementById('policy-session-timeout').value = p.session_timeout || 3600;
  document.getElementById('policy-max-failed-attempts').value = p.max_failed_attempts || 5;
  document.getElementById('security-policy-status').textContent = '';
  form.style.display = 'block';
}
function securitySetActiveTab(tab) {
  document.querySelectorAll('#admin-security-tabs [data-security-tab]').forEach((button) => {
    const active = button.getAttribute('data-security-tab') === tab;
    button.classList.toggle('active', active);
    button.setAttribute('aria-selected', active ? 'true' : 'false');
  });
  const panel = document.getElementById('security-content');
  if (panel) panel.setAttribute('aria-labelledby', 'security-tab-' + tab);
}
function securityLoadTab(tab) {
  securitySetActiveTab(tab);
  if (tab !== 'oauth2') securityOAuth2Hide();
  if (tab !== 'saml') securitySamlHide();
  if (tab !== 'policies') securityPolicyHide();
  if (tab === 'saml') {
    securityLoadJson('/api/enterprise/security/saml/providers', securitySaml);
  } else if (tab === 'policies') {
    securityLoadJson('/api/enterprise/security/policies', securityPolicies);
  } else if (tab === 'rotation') {
    securityLoadJson('/api/v1/admin/secrets/rotation', securityRotation);
  } else {
    securityLoadJson('/api/enterprise/security/oauth2/providers', securityOAuth2);
  }
}
document.getElementById('admin-security-tabs').addEventListener('click', (event) => {
  const button = event.target.closest('button[data-security-tab]');
  if (!button) return;
  securityLoadTab(button.getAttribute('data-security-tab'));
});
document.getElementById('security-content').addEventListener('click', async (event) => {
  const button = event.target.closest('button[data-security-action]');
  if (!button) return;
  const action = button.dataset.securityAction;
  const name = button.dataset.name || '';
  const pageStatus = document.getElementById('security-status');
  if (action === 'oauth2-refresh') {
    securityLoadJson('/api/enterprise/security/oauth2/providers', securityOAuth2);
  } else if (action === 'oauth2-create') {
    securityOAuth2Show('create', null);
  } else if (action === 'oauth2-edit') {
    try {
      const provider = await securityFetchJson('/api/enterprise/security/oauth2/providers/' + encodeURIComponent(name));
      securityOAuth2Show('edit', provider);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'load failed: ' + error;
    }
  } else if (action === 'oauth2-delete') {
    if (!confirm('Delete OAuth2 provider "' + name + '"? This action cannot be undone.')) return;
    try {
      await securityPost('/api/topcoat/security/oauth2/delete', [name]);
      if (pageStatus) pageStatus.textContent = 'OAuth2 provider deleted: ' + name;
      securityOAuth2Hide();
      securityLoadJson('/api/enterprise/security/oauth2/providers', securityOAuth2);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'delete failed: ' + error;
    }
  } else if (action === 'saml-refresh') {
    securityLoadJson('/api/enterprise/security/saml/providers', securitySaml);
  } else if (action === 'saml-create') {
    securitySamlShow('create', null);
  } else if (action === 'saml-edit') {
    try {
      const provider = await securityFetchJson('/api/enterprise/security/saml/providers/' + encodeURIComponent(name));
      securitySamlShow('edit', provider);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'load failed: ' + error;
    }
  } else if (action === 'saml-delete') {
    if (!confirm('Delete SAML provider "' + name + '"? This action cannot be undone.')) return;
    try {
      await securityPost('/api/topcoat/security/saml/delete', [name]);
      if (pageStatus) pageStatus.textContent = 'SAML provider deleted: ' + name;
      securitySamlHide();
      securityLoadJson('/api/enterprise/security/saml/providers', securitySaml);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'delete failed: ' + error;
    }
  } else if (action === 'policies-refresh') {
    securityLoadJson('/api/enterprise/security/policies', securityPolicies);
  } else if (action === 'policies-create') {
    securityPolicyShow('create', null);
  } else if (action === 'policies-edit') {
    try {
      const policy = await securityFetchJson('/api/enterprise/security/policies/' + encodeURIComponent(name));
      securityPolicyShow('edit', policy);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'load failed: ' + error;
    }
  } else if (action === 'policies-delete') {
    if (!confirm('Delete security policy "' + name + '"? This action cannot be undone.')) return;
    try {
      await securityPost('/api/topcoat/security/policies/delete', [name]);
      if (pageStatus) pageStatus.textContent = 'Security policy deleted: ' + name;
      securityPolicyHide();
      securityLoadJson('/api/enterprise/security/policies', securityPolicies);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'delete failed: ' + error;
    }
  } else if (action === 'rotation-refresh') {
    securityLoadJson('/api/v1/admin/secrets/rotation', securityRotation);
  } else if (action === 'rotation-rotate') {
    const kind = button.dataset.kind || '';
    try {
      const encoded = JSON.parse(await securityPost('/api/topcoat/secrets/rotate', [kind]));
      const report = typeof encoded === 'string' ? JSON.parse(encoded) : encoded;
      if (pageStatus) pageStatus.textContent = report && report.success
        ? 'Secret rotation completed: ' + kind
        : 'Rotation finished with hook errors: ' + kind;
      securityLoadJson('/api/v1/admin/secrets/rotation', securityRotation);
    } catch (error) {
      if (pageStatus) pageStatus.textContent = 'rotation failed: ' + error;
    }
  }
});
document.getElementById('oauth2-cancel').addEventListener('click', securityOAuth2Hide);
document.getElementById('security-oauth2-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const mode = document.getElementById('oauth2-mode').value;
  const name = document.getElementById('oauth2-name').value.trim();
  const status = document.getElementById('security-oauth2-status');
  const config = {
    client_id: document.getElementById('oauth2-client-id').value,
    client_secret: document.getElementById('oauth2-client-secret').value,
    authorization_url: document.getElementById('oauth2-auth-url').value,
    token_url: document.getElementById('oauth2-token-url').value,
    redirect_uri: document.getElementById('oauth2-redirect-uri').value,
    scopes: document.getElementById('oauth2-scopes').value.split(',').map((s) => s.trim()).filter((s) => s),
  };
  const enabled = document.getElementById('oauth2-enabled').checked;
  try {
    if (mode === 'edit') {
      await securityPost('/api/topcoat/security/oauth2/update', [name, JSON.stringify({ config: config, enabled: enabled })]);
      status.textContent = 'OAuth2 provider updated.';
    } else {
      await securityPost('/api/topcoat/security/oauth2/create', [JSON.stringify({ name: name, config: config, enabled: enabled })]);
      status.textContent = 'OAuth2 provider registered.';
    }
    securityOAuth2Hide();
    securityLoadJson('/api/enterprise/security/oauth2/providers', securityOAuth2);
  } catch (error) {
    status.textContent = 'save failed: ' + error;
  }
});
document.getElementById('saml-cancel').addEventListener('click', securitySamlHide);
document.getElementById('security-saml-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const mode = document.getElementById('saml-mode').value;
  const name = document.getElementById('saml-name').value.trim();
  const status = document.getElementById('security-saml-status');
  const config = {
    entity_id: document.getElementById('saml-entity-id').value,
    sso_url: document.getElementById('saml-sso-url').value,
    slo_url: document.getElementById('saml-slo-url').value || null,
    certificate: document.getElementById('saml-certificate').value,
    attribute_mapping: securityParseMapping(document.getElementById('saml-attribute-mapping').value),
  };
  const enabled = document.getElementById('saml-enabled').checked;
  try {
    if (mode === 'edit') {
      await securityPost('/api/topcoat/security/saml/update', [name, JSON.stringify({ config: config, enabled: enabled })]);
      status.textContent = 'SAML provider updated.';
    } else {
      await securityPost('/api/topcoat/security/saml/create', [JSON.stringify({ name: name, config: config, enabled: enabled })]);
      status.textContent = 'SAML provider registered.';
    }
    securitySamlHide();
    securityLoadJson('/api/enterprise/security/saml/providers', securitySaml);
  } catch (error) {
    status.textContent = 'save failed: ' + error;
  }
});
document.getElementById('policy-cancel').addEventListener('click', securityPolicyHide);
document.getElementById('security-policy-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const mode = document.getElementById('policy-mode').value;
  const name = document.getElementById('policy-name').value.trim();
  const status = document.getElementById('security-policy-status');
  const policy = {
    name: name,
    description: document.getElementById('policy-description').value,
    allowed_ip_ranges: document.getElementById('policy-ip-ranges').value.split(',').map((s) => s.trim()).filter((s) => s),
    require_mfa: document.getElementById('policy-require-mfa').checked,
    session_timeout: parseInt(document.getElementById('policy-session-timeout').value, 10) || 0,
    max_failed_attempts: parseInt(document.getElementById('policy-max-failed-attempts').value, 10) || 0,
  };
  try {
    if (mode === 'edit') {
      await securityPost('/api/topcoat/security/policies/update', [name, JSON.stringify(policy)]);
      status.textContent = 'Security policy updated.';
    } else {
      await securityPost('/api/topcoat/security/policies/create', [JSON.stringify({ name: name, policy: policy })]);
      status.textContent = 'Security policy created.';
    }
    securityPolicyHide();
    securityLoadJson('/api/enterprise/security/policies', securityPolicies);
  } catch (error) {
    status.textContent = 'save failed: ' + error;
  }
});
wireLoadInto('sso-store-badge', '/api/enterprise/security/sso/store');
wireLoadInto('policy-store-badge', '/api/enterprise/policy/store');
securityLoadTab('oauth2');
setInterval(() => {
  wireLoadInto('sso-store-badge', '/api/enterprise/security/sso/store');
  wireLoadInto('policy-store-badge', '/api/enterprise/policy/store');
}, 30000);
"#,
    );
    script
}

/// Security management (TC-9b D6a..D6e): the legacy `/ui/admin/security`
/// shell - SSO/policy store badges and four tabs (OAuth2, SAML, policies,
/// secret rotation) reading the same enterprise wires, plus the OAuth2, SAML
/// and security policy write forms backed by the guarded
/// `/api/topcoat/security/{oauth2,saml,policies}/*` procedures, and secret
/// rotation backed by `/api/topcoat/secrets/rotate`.
#[cfg(feature = "enterprise")]
#[page("/admin/security")]
async fn admin_security(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Security Management")</title></head>
            <body>
                <h1>("Security Management")</h1>
                <div>
                    <span>("SSO store")</span>
                    <div id="sso-store-badge"></div>
                </div>
                <div>
                    <span>("Policy store")</span>
                    <div id="policy-store-badge"></div>
                </div>
                <div id="admin-security-tabs" role="tablist" aria-label="Security management">
                    <button type="button" class="tab active" id="security-tab-oauth2" role="tab" aria-selected="true" aria-controls="security-content" data-security-tab="oauth2">("OAuth2 Providers")</button>
                    <button type="button" class="tab" id="security-tab-saml" role="tab" aria-selected="false" aria-controls="security-content" tabindex="-1" data-security-tab="saml">("SAML Providers")</button>
                    <button type="button" class="tab" id="security-tab-policies" role="tab" aria-selected="false" aria-controls="security-content" tabindex="-1" data-security-tab="policies">("Security Policies")</button>
                    <button type="button" class="tab" id="security-tab-rotation" role="tab" aria-selected="false" aria-controls="security-content" tabindex="-1" data-security-tab="rotation">("Secret rotation")</button>
                </div>
                <div id="security-content" role="tabpanel" aria-labelledby="security-tab-oauth2" tabindex="0"></div>
                <p id="security-status" role="status"></p>
                <form id="security-oauth2-form" style="display:none">
                    <h2>("OAuth2 provider")</h2>
                    <input type="hidden" id="oauth2-mode" value="create">
                    <label for="oauth2-name">("Name")</label>
                    <input id="oauth2-name" required="required">
                    <label for="oauth2-client-id">("Client ID")</label>
                    <input id="oauth2-client-id" required="required">
                    <label for="oauth2-client-secret">("Client secret")</label>
                    <input id="oauth2-client-secret" type="password" required="required">
                    <label for="oauth2-auth-url">("Authorization URL")</label>
                    <input id="oauth2-auth-url" required="required">
                    <label for="oauth2-token-url">("Token URL")</label>
                    <input id="oauth2-token-url" required="required">
                    <label for="oauth2-redirect-uri">("Redirect URI")</label>
                    <input id="oauth2-redirect-uri" required="required">
                    <label for="oauth2-scopes">("Scopes (comma separated)")</label>
                    <input id="oauth2-scopes">
                    <label><input id="oauth2-enabled" type="checkbox" checked="checked">("Enabled")</label>
                    <button type="submit">("Save")</button>
                    <button type="button" id="oauth2-cancel">("Cancel")</button>
                    <p id="security-oauth2-status" role="status"></p>
                </form>
                <form id="security-saml-form" style="display:none">
                    <h2>("SAML provider")</h2>
                    <input type="hidden" id="saml-mode" value="create">
                    <label for="saml-name">("Name")</label>
                    <input id="saml-name" required="required">
                    <label for="saml-entity-id">("Entity ID")</label>
                    <input id="saml-entity-id" required="required">
                    <label for="saml-sso-url">("SSO URL")</label>
                    <input id="saml-sso-url" required="required">
                    <label for="saml-slo-url">("SLO URL (optional)")</label>
                    <input id="saml-slo-url">
                    <label for="saml-certificate">("X.509 certificate")</label>
                    <textarea id="saml-certificate" required="required"></textarea>
                    <label for="saml-attribute-mapping">("Attribute mapping (key: value per line)")</label>
                    <textarea id="saml-attribute-mapping"></textarea>
                    <label><input id="saml-enabled" type="checkbox" checked="checked">("Enabled")</label>
                    <button type="submit">("Save")</button>
                    <button type="button" id="saml-cancel">("Cancel")</button>
                    <p id="security-saml-status" role="status"></p>
                </form>
                <form id="security-policy-form" style="display:none">
                    <h2>("Security policy")</h2>
                    <input type="hidden" id="policy-mode" value="create">
                    <label for="policy-name">("Name")</label>
                    <input id="policy-name" required="required">
                    <label for="policy-description">("Description")</label>
                    <textarea id="policy-description"></textarea>
                    <label for="policy-ip-ranges">("Allowed IP ranges (CIDR, comma separated)")</label>
                    <input id="policy-ip-ranges">
                    <label><input id="policy-require-mfa" type="checkbox">("Require MFA")</label>
                    <label for="policy-session-timeout">("Session timeout (seconds)")</label>
                    <input id="policy-session-timeout" type="number" min="60" value="3600" required="required">
                    <label for="policy-max-failed-attempts">("Max failed login attempts")</label>
                    <input id="policy-max-failed-attempts" type="number" min="1" value="5" required="required">
                    <button type="submit">("Save")</button>
                    <button type="button" id="policy-cancel">("Cancel")</button>
                    <p id="security-policy-status" role="status"></p>
                </form>
                <script>(admin_security_script())</script>
            </body>
        </html>
    })
}

/// Security advisories (TC-9b): the legacy stub list plus the acknowledge
/// action the axum handler serves under `admin:all`.
#[cfg(feature = "enterprise")]
#[page("/admin/security-advisories")]
async fn admin_security_advisories(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Security advisories")</title></head>
            <body>
                <h1>("Security advisories")</h1>
                <p>("Galaxy §9.6 advisory stub list; acknowledge records audit metric (PH-S573).")</p>
                <div id="data"></div>
                <form id="advisory-ack-form">
                    <input id="advisory-ack-id" placeholder="advisory id (e.g. CVE-2026-0001)" required="required">
                    <button type="submit">("Acknowledge")</button>
                    <p id="advisory-ack-status" role="status"></p>
                </form>
                <script>(admin_security_advisories_script())</script>
            </body>
        </html>
    })
}

/// Grid verification checker (TC-9b): the legacy read-only task/metrics view.
#[cfg(feature = "enterprise")]
#[page("/admin/grid-verification")]
async fn admin_grid_verification(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Grid verification")</title></head>
            <body>
                <h1>("Grid verification")</h1>
                <p>("Read-only view of pending Galaxy verification checker tasks (PH-S494).")</p>
                <h2>("Checker tasks")</h2>
                <div id="data"></div>
                <h2>("Verification metrics")</h2>
                <div id="data2"></div>
                <script>(wires_script(&[("data", "/api/v1/grid/verification-checker/tasks"), ("data2", "/api/v1/grid/verification-metrics")], 10000))</script>
            </body>
        </html>
    })
}

/// Grid replication/pricing metrics (TC-9b): the legacy read-only counters.
#[cfg(feature = "enterprise")]
#[page("/admin/grid-replication-pricing")]
async fn admin_grid_replication_pricing(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Grid replication/pricing")</title></head>
            <body>
                <h1>("Grid replication/pricing")</h1>
                <p>("Read-only Galaxy replication tier and pricing oracle counters (PH-S690/S691).")</p>
                <h2>("Replication metrics")</h2>
                <div id="data"></div>
                <h2>("Pricing metrics")</h2>
                <div id="data2"></div>
                <script>(wires_script(&[("data", "/api/v1/grid/replication-metrics"), ("data2", "/api/v1/grid/pricing-metrics")], 15000))</script>
            </body>
        </html>
    })
}

/// Payout batch snapshot (TC-9b): the legacy read-only batch/history and
/// settlement/trust metrics wires.
#[cfg(feature = "enterprise")]
#[page("/admin/payout-batch")]
async fn admin_payout_batch(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Payout batch")</title></head>
            <body>
                <h1>("Payout batch")</h1>
                <h2>("Latest batch")</h2>
                <div id="data"></div>
                <h2>("History (last 5)")</h2>
                <div id="data2"></div>
                <h2>("Settlement metrics")</h2>
                <div id="data3"></div>
                <h2>("Trust metrics")</h2>
                <div id="data4"></div>
                <script>(wires_script(&[("data", "/api/v1/grid/payout-batch"), ("data2", "/api/v1/grid/payout-batch/history?limit=5"), ("data3", "/api/v1/grid/settlement-metrics"), ("data4", "/api/v1/grid/trust-metrics")], 15000))</script>
            </body>
        </html>
    })
}

/// List + upsert glue for the network profiles page (TC-9b).
#[cfg(feature = "enterprise")]
fn admin_network_profiles_script() -> String {
    r#"
function npHeaders(extra) {
  const headers = extra || {};
  const token = localStorage.getItem('poolai_token') || '';
  if (token) headers.authorization = 'Bearer ' + token;
  return headers;
}
async function npLoad() {
  const el = document.getElementById('data');
  if (!el) return;
  try {
    const listResponse = await fetch('/api/v1/grid/network-profiles', { credentials: 'same-origin', headers: npHeaders() });
    const list = await listResponse.json();
    const ids = (list && list.peer_ids) || [];
    const profiles = {};
    await Promise.all(ids.map(async (id) => {
      try {
        const response = await fetch('/api/v1/grid/network-profiles/' + encodeURIComponent(id), { credentials: 'same-origin', headers: npHeaders() });
        profiles[id] = await response.json();
      } catch (_) {
        profiles[id] = {};
      }
    }));
    const pre = document.createElement('pre');
    pre.textContent = JSON.stringify({ peer_ids: ids, profiles }, null, 2);
    el.innerHTML = '';
    el.appendChild(pre);
  } catch (error) {
    el.textContent = 'fetch error: ' + error;
  }
}
document.getElementById('network-profile-upsert-form').addEventListener('submit', async (event) => {
  event.preventDefault();
  const status = document.getElementById('network-profile-upsert-status');
  const peerId = document.getElementById('network-profile-peer').value.trim();
  const body = {
    network_profile: {
      region: document.getElementById('network-profile-region').value.trim(),
      latency_ms_p50: Number(document.getElementById('network-profile-latency').value || '0'),
      bandwidth_mbps: Number(document.getElementById('network-profile-bandwidth').value || '0'),
      egress_policy: document.getElementById('network-profile-egress').value,
    },
  };
  if (!peerId || !body.network_profile.region) {
    status.textContent = 'Peer id and region required.';
    return;
  }
  try {
    const response = await fetch('/api/v1/grid/network-profiles/' + encodeURIComponent(peerId), {
      method: 'PUT',
      headers: npHeaders({ 'content-type': 'application/json' }),
      body: JSON.stringify(body),
    });
    const text = await response.text();
    status.textContent = response.ok ? 'Profile saved.' : 'Save failed (' + response.status + '): ' + text;
    if (response.ok) npLoad();
  } catch (error) {
    status.textContent = 'Save failed: ' + error;
  }
});
npLoad();
setInterval(npLoad, 15000);
"#
    .to_string()
}

/// Network profiles (TC-9b): the legacy persisted peer profiles + upsert.
///
/// The axum PUT route is unauthenticated today, so the form keeps calling it
/// directly - no new procedure and no invented permission (UIX-8.1/8.2).
#[cfg(feature = "enterprise")]
#[page("/admin/network-profiles")]
async fn admin_network_profiles(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Network profiles")</title></head>
            <body>
                <h1>("Network profiles")</h1>
                <p>("Persisted peer profiles (Galaxy §8.1). Upsert via PUT (PH-S596).")</p>
                <form id="network-profile-upsert-form">
                    <label for="network-profile-peer">("Peer")</label>
                    <input id="network-profile-peer" type="text" required="required" autocomplete="off">
                    <label for="network-profile-region">("Region")</label>
                    <input id="network-profile-region" type="text" required="required" autocomplete="off">
                    <label for="network-profile-latency">("Latency p50")</label>
                    <input id="network-profile-latency" type="number" min="0">
                    <label for="network-profile-bandwidth">("Bandwidth Mbps")</label>
                    <input id="network-profile-bandwidth" type="number" min="0">
                    <label for="network-profile-egress">("Egress")</label>
                    <select id="network-profile-egress">
                        <option value="direct">("direct")</option>
                        <option value="lan_only">("lan_only")</option>
                        <option value="vpn_proxy">("vpn_proxy")</option>
                        <option value="white_ip">("white_ip")</option>
                    </select>
                    <button type="submit">("Save profile")</button>
                    <span id="network-profile-upsert-status" role="status"></span>
                </form>
                <div id="data"></div>
                <script>(admin_network_profiles_script())</script>
            </body>
        </html>
    })
}

/// Admin VM management (TC-9b): the legacy `/ui/admin/vm` page's instance
/// list and lifecycle forms. It reuses the already-guarded vm_create /
/// vm_delete / vm_action procedures (same axum bars) and the `/ui/vm` script.
#[cfg(feature = "enterprise")]
#[page("/admin/vm")]
async fn admin_vm_page(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("VM Management")</title></head>
            <body>
                <h1>("VM Management")</h1>
                <div id="data"></div>
                <form id="vm-create">
                    <h2>("Create VM instance")</h2>
                    <input id="vm-name" placeholder="name" required="required">
                    <select id="vm-isolation">
                        <option value="ProcessSandbox">"ProcessSandbox"</option>
                        <option value="HardwareVm">"HardwareVm"</option>
                    </select>
                    <button type="submit">("Create")</button>
                    <p id="vm-create-status" role="status"></p>
                </form>
                <form id="vm-delete">
                    <h2>("Delete VM instance")</h2>
                    <input id="vm-delete-id" placeholder="instance id (uuid)" required="required">
                    <button type="submit">("Delete")</button>
                    <p id="vm-delete-status" role="status"></p>
                </form>
                <form id="vm-action">
                    <h2>("VM action")</h2>
                    <input id="vm-action-id" placeholder="instance id (uuid)" required="required">
                    <select id="vm-action-op">
                        <option value="start">"start"</option>
                        <option value="stop">"stop"</option>
                        <option value="restart">"restart"</option>
                    </select>
                    <button type="submit">("Run")</button>
                    <p id="vm-action-status" role="status"></p>
                </form>
                <script>(vm_script())</script>
            </body>
        </html>
    })
}

/// Trusted raw script node (TC-9b monitoring): Topcoat escapes dynamic
/// text (`&` becomes `&amp;`), which corrupts inline JS (`&&`, `=>`, query
/// strings) inside a raw-text `<script>` element. Repo-owned script text
/// renders verbatim through this wrapper, like GSV's `RawHtml`. Never pass
/// user input through it (XSS).
#[cfg(feature = "enterprise")]
struct RawScript(String);

#[cfg(feature = "enterprise")]
impl topcoat::view::NodeViewParts for RawScript {
    fn into_view_parts(self, _cx: &Cx, parts: &mut topcoat::view::PartsWriter<'_>) {
        parts.push_str_unescaped(&self.0);
    }
}

/// Monitoring glue (TC-9b): the legacy page's store badge, 24h metric
/// tables, ML pipeline panel, active alerts with Acknowledge row actions,
/// dashboards, alert rules and the two create forms, polling every 5s like
/// the legacy `poolaiStartMetricsPolling(loadMonitoring, 5000)`. The legacy
/// wasm chart/panel renderers are gone (TC-6), so metrics and ML pipelines
/// render as D1 tables; writes go through the guarded monitoring procedures
/// with the same `admin:all` / `write:monitoring` bar as the axum handlers.
#[cfg(feature = "enterprise")]
fn admin_monitoring_script() -> String {
    let mut script = wire_renderer_script().to_string();
    script.push_str(
        r#"
function monitoringSetStatus(text) {
  const status = document.getElementById('monitoring-status');
  if (status) status.textContent = text;
}
async function monitoringFetchJson(url) {
  const response = await fetch(url, { credentials: 'same-origin', headers: wireHeaders() });
  const text = await response.text();
  if (!response.ok) throw new Error('HTTP ' + response.status + ': ' + text);
  return JSON.parse(text);
}
async function monitoringLoadStore() {
  const el = document.getElementById('monitoring-store-badge');
  if (!el) return;
  try {
    const wire = await monitoringFetchJson('/api/enterprise/monitoring/store');
    const mode = String((wire && wire.mode) || 'memory').toLowerCase();
    const configured = !!(wire && wire.configured);
    const path = wire && wire.durable_path ? ' · ' + String(wire.durable_path) : '';
    el.textContent = 'Monitoring store: ' + mode + ' (' + (configured ? 'configured' : 'unconfigured') + ')' + path;
  } catch (_) {
    el.textContent = 'Monitoring store wire unavailable';
  }
}
function monitoringTable(el, columns, rows, emptyText) {
  el.innerHTML = '';
  if (!rows.length) {
    el.appendChild(wireCell('p', emptyText));
    return;
  }
  const table = document.createElement('table');
  const head = document.createElement('thead');
  const headRow = document.createElement('tr');
  columns.forEach((label) => headRow.appendChild(wireCell('th', label)));
  head.appendChild(headRow);
  table.appendChild(head);
  const body = document.createElement('tbody');
  rows.forEach((cells) => {
    const tr = document.createElement('tr');
    cells.forEach((cell) => {
      if (cell && typeof cell === 'object' && cell.nodeType) {
        tr.appendChild(cell);
      } else {
        tr.appendChild(wireCell('td', cell === null || cell === undefined ? '' : String(cell)));
      }
    });
    body.appendChild(tr);
  });
  table.appendChild(body);
  el.appendChild(table);
}
function monitoringRenderAlerts(alerts) {
  const el = document.getElementById('monitoring-alerts');
  const count = document.getElementById('monitoring-alerts-count');
  if (count) count.textContent = '(' + alerts.length + ')';
  if (!el) return;
  const rows = alerts.map((alert) => {
    const actions = document.createElement('td');
    if (!alert.acknowledged) {
      const ack = document.createElement('button');
      ack.type = 'button';
      ack.textContent = 'Acknowledge';
      ack.setAttribute('data-alert-ack', alert.id || '');
      actions.appendChild(ack);
    }
    return [
      alert.severity,
      alert.metric,
      alert.current_value,
      alert.threshold,
      alert.triggered_at,
      alert.acknowledged ? 'Acknowledged' : 'Active',
      actions,
    ];
  });
  monitoringTable(el, ['Severity', 'Metric', 'Current Value', 'Threshold', 'Triggered', 'Status', 'Actions'], rows, 'No active alerts');
}
function monitoringRenderDashboards(dashboards) {
  const el = document.getElementById('monitoring-dashboards');
  const count = document.getElementById('monitoring-dashboards-count');
  if (count) count.textContent = '(' + dashboards.length + ')';
  if (!el) return;
  const rows = dashboards.map((dashboard) => [
    dashboard.name,
    dashboard.description || '—',
    Array.isArray(dashboard.metrics) ? dashboard.metrics.join(', ') : '',
    dashboard.is_public ? 'Public' : 'Private',
    dashboard.created_at,
  ]);
  monitoringTable(el, ['Name', 'Description', 'Metrics', 'Public', 'Created'], rows, 'No dashboards created');
}
function monitoringRenderAlertRules(rules) {
  const el = document.getElementById('monitoring-alert-rules');
  const count = document.getElementById('monitoring-alert-rules-count');
  if (count) count.textContent = '(' + rules.length + ')';
  if (!el) return;
  const rows = rules.map((rule) => [
    rule.name || 'unnamed',
    rule.metric,
    rule.operator || '>',
    rule.threshold,
    rule.severity || 'WARNING',
    rule.enabled ? 'Enabled' : 'Disabled',
  ]);
  monitoringTable(el, ['Name', 'Metric', 'Operator', 'Threshold', 'Severity', 'Status'], rows, 'No alert rules');
}
async function monitoringLoadMetrics() {
  const end = new Date();
  const start = new Date(end.getTime() - 24 * 60 * 60 * 1000);
  const names = ['cpu_usage', 'memory_usage', 'request_rate'];
  await Promise.all(names.map(async (name) => {
    const el = document.getElementById('monitoring-metric-' + name);
    if (!el) return;
    const url = '/api/enterprise/monitoring/metrics?metric=' + encodeURIComponent(name) +
      '&start_time=' + encodeURIComponent(start.toISOString()) +
      '&end_time=' + encodeURIComponent(end.toISOString()) + '&limit=200';
    try {
      const data = await monitoringFetchJson(url);
      wireRenderTable(el, Array.isArray(data) ? data : []);
    } catch (error) {
      el.textContent = 'fetch error: ' + error;
    }
  }));
}
async function monitoringLoadMlPipelines() {
  const el = document.getElementById('monitoring-ml-pipelines');
  if (!el) return;
  try {
    const data = await monitoringFetchJson('/api/enterprise/ai-ml/pipeline');
    wireRenderTable(el, data);
  } catch (error) {
    el.textContent = 'ML pipeline API unavailable: ' + error;
  }
}
async function monitoringLoad() {
  try {
    const results = await Promise.all([
      monitoringFetchJson('/api/enterprise/monitoring/alerts?acknowledged=false&limit=20'),
      monitoringFetchJson('/api/enterprise/monitoring/dashboards'),
      monitoringFetchJson('/api/enterprise/monitoring/alert-rules').catch(() => []),
    ]);
    monitoringRenderAlerts(Array.isArray(results[0]) ? results[0] : []);
    monitoringRenderDashboards(Array.isArray(results[1]) ? results[1] : []);
    monitoringRenderAlertRules(Array.isArray(results[2]) ? results[2] : []);
  } catch (error) {
    monitoringSetStatus('Error loading monitoring: ' + error);
  }
  monitoringLoadMetrics();
__ML_LOAD__
}
async function monitoringProcedure(url, args, okText) {
  const token = localStorage.getItem('poolai_token') || '';
  const response = await fetch(url, {
    method: 'POST',
    headers: { 'content-type': 'application/json', 'authorization': token ? 'Bearer ' + token : '' },
    body: JSON.stringify(args),
  });
  const text = await response.text();
  monitoringSetStatus(response.ok ? okText : 'Failed (' + response.status + '): ' + text);
  if (response.ok) monitoringLoad();
  return response.ok;
}
document.getElementById('monitoring-refresh').addEventListener('click', async () => {
  monitoringLoadStore();
  await monitoringLoad();
  monitoringSetStatus('Monitoring refreshed');
});
document.getElementById('ml-demo-btn').addEventListener('click', async (event) => {
  const btn = event.currentTarget;
  btn.disabled = true;
  btn.textContent = 'Running demo…';
  try {
    await monitoringFetchJson('/api/enterprise/ai-ml/pipeline/demo');
    monitoringSetStatus('ML demo pipeline completed');
    monitoringLoad();
  } catch (error) {
    monitoringSetStatus('Error: ' + error);
  } finally {
    btn.disabled = false;
    btn.textContent = 'Run ML Demo';
  }
});
document.getElementById('monitoring-create-dashboard-btn').addEventListener('click', () => {
  document.getElementById('dashboardName').focus();
});
document.getElementById('monitoring-create-rule-btn').addEventListener('click', () => {
  document.getElementById('alertRuleName').focus();
});
document.getElementById('monitoring-alerts').addEventListener('click', (event) => {
  const target = event.target;
  if (!target || typeof target.getAttribute !== 'function') return;
  const id = target.getAttribute('data-alert-ack');
  if (id) {
    monitoringProcedure('/api/topcoat/monitoring/alerts/acknowledge', [id], 'Alert acknowledged')
      .catch((error) => monitoringSetStatus('Error: ' + error));
  }
});
document.getElementById('createDashboardForm').addEventListener('submit', async (event) => {
  event.preventDefault();
  const payload = {
    name: document.getElementById('dashboardName').value,
    description: document.getElementById('dashboardDescription').value || null,
    metrics: document.getElementById('dashboardMetrics').value.split(',').map((s) => s.trim()).filter((s) => s),
    layout: document.getElementById('dashboardLayout').value || null,
    is_public: document.getElementById('dashboardIsPublic').checked,
  };
  try {
    const ok = await monitoringProcedure(
      '/api/topcoat/monitoring/dashboards/create',
      [JSON.stringify(payload)],
      'Dashboard created successfully'
    );
    if (ok) event.target.reset();
  } catch (error) {
    monitoringSetStatus('Error: ' + error);
  }
});
document.getElementById('createAlertRuleForm').addEventListener('submit', async (event) => {
  event.preventDefault();
  const payload = {
    name: document.getElementById('alertRuleName').value,
    metric: document.getElementById('alertRuleMetric').value,
    threshold: parseFloat(document.getElementById('alertRuleThreshold').value),
    operator: document.getElementById('alertRuleOperator').value,
    severity: document.getElementById('alertRuleSeverity').value,
    enabled: document.getElementById('alertRuleEnabled').checked,
  };
  try {
    const ok = await monitoringProcedure(
      '/api/topcoat/monitoring/alert-rules/create',
      [JSON.stringify(payload)],
      'Alert rule created successfully'
    );
    if (ok) event.target.reset();
  } catch (error) {
    monitoringSetStatus('Error: ' + error);
  }
});
monitoringLoadStore();
monitoringLoad();
setInterval(monitoringLoad, 5000);
"#,
    );
    // The ML pipeline API is mounted only with `enterprise` + `ml`; without
    // `ml` the panel stays an honest unavailable note, like the legacy page.
    let ml_load = if cfg!(feature = "ml") {
        "  monitoringLoadMlPipelines();"
    } else {
        ""
    };
    script.replace("__ML_LOAD__", ml_load)
}

/// Admin monitoring dashboard (TC-9b): store badge, 24h metrics, ML
/// pipeline panel, active alerts, dashboards, alert rules and the legacy
/// create forms. Enterprise-gated like the legacy `/ui/admin/monitoring`
/// route.
#[cfg(feature = "enterprise")]
#[page("/admin/monitoring")]
async fn admin_monitoring(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    let ml_hint = if cfg!(feature = "ml") {
        "Live from /api/enterprise/ai-ml/pipeline (enterprise + ml build)."
    } else {
        "ML pipeline API unavailable. Build with enterprise + ml features to enable AI/ML pipelines."
    };
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>("Monitoring Dashboard")</title></head>
            <body>
                <h1>("Monitoring Dashboard")</h1>
                <p>
                    <span id="monitoring-store-badge">("Loading store…")</span>
                </p>
                <p>
                    <button id="monitoring-refresh" type="button">("Refresh")</button>
                    <button id="ml-demo-btn" type="button">("Run ML Demo")</button>
                    <button id="monitoring-create-dashboard-btn" type="button">("Create Dashboard")</button>
                    <button id="monitoring-create-rule-btn" type="button">("Create Alert Rule")</button>
                </p>
                <p id="monitoring-status" role="status"></p>
                <section>
                    <h2>("Metrics Visualization (Last 24 Hours)")</h2>
                    <h3>("cpu_usage")</h3>
                    <div id="monitoring-metric-cpu_usage"></div>
                    <h3>("memory_usage")</h3>
                    <div id="monitoring-metric-memory_usage"></div>
                    <h3>("request_rate")</h3>
                    <div id="monitoring-metric-request_rate"></div>
                </section>
                <section>
                    <h2>("ML Pipeline Step Metrics")</h2>
                    <p>(ml_hint)</p>
                    <div id="monitoring-ml-pipelines"></div>
                </section>
                <section>
                    <h2>("Active Alerts") <span id="monitoring-alerts-count"></span></h2>
                    <div id="monitoring-alerts"></div>
                </section>
                <section>
                    <h2>("Dashboards") <span id="monitoring-dashboards-count"></span></h2>
                    <div id="monitoring-dashboards"></div>
                </section>
                <section>
                    <h2>("Alert Rules") <span id="monitoring-alert-rules-count"></span></h2>
                    <div id="monitoring-alert-rules"></div>
                </section>
                <section>
                    <h2>("Create Dashboard")</h2>
                    <form id="createDashboardForm">
                        <label for="dashboardName">("Dashboard Name")</label>
                        <input id="dashboardName" type="text" required="required" placeholder="My Dashboard">
                        <label for="dashboardDescription">("Description")</label>
                        <textarea id="dashboardDescription" rows="3" placeholder="Dashboard description"></textarea>
                        <label for="dashboardMetrics">("Metrics (comma-separated)")</label>
                        <input id="dashboardMetrics" type="text" required="required" placeholder="cpu_usage, memory_usage, request_rate">
                        <label for="dashboardLayout">("Layout (JSON, optional)")</label>
                        <textarea id="dashboardLayout" rows="5"></textarea>
                        <label for="dashboardIsPublic">
                            <input id="dashboardIsPublic" type="checkbox">
                            ("Public Dashboard")
                        </label>
                        <button type="submit">("Create")</button>
                    </form>
                </section>
                <section>
                    <h2>("Create Alert Rule")</h2>
                    <form id="createAlertRuleForm">
                        <label for="alertRuleName">("Rule Name")</label>
                        <input id="alertRuleName" type="text" required="required" placeholder="high-cpu-alert">
                        <label for="alertRuleMetric">("Metric Name")</label>
                        <input id="alertRuleMetric" type="text" required="required" placeholder="cpu_usage">
                        <label for="alertRuleOperator">("Operator")</label>
                        <select id="alertRuleOperator" required="required">
                            <option value=">">("Greater than (>)")</option>
                            <option value="<">("Less than (<)")</option>
                            <option value=">=">("Greater or equal (>=)")</option>
                            <option value="<=">("Less or equal (<=)")</option>
                            <option value="==">("Equal (==)")</option>
                        </select>
                        <label for="alertRuleThreshold">("Threshold")</label>
                        <input id="alertRuleThreshold" type="number" required="required" step="0.1" placeholder="90.0">
                        <label for="alertRuleSeverity">("Severity")</label>
                        <select id="alertRuleSeverity" required="required">
                            <option value="Info">("Info")</option>
                            <option value="Warning" selected="selected">("Warning")</option>
                            <option value="Error">("Error")</option>
                            <option value="Critical">("Critical")</option>
                        </select>
                        <label for="alertRuleEnabled">
                            <input id="alertRuleEnabled" type="checkbox" checked="checked">
                            ("Enabled")
                        </label>
                        <button type="submit">("Create")</button>
                    </form>
                </section>
                <script>(RawScript(admin_monitoring_script()))</script>
            </body>
        </html>
    })
}

/// TC-9b: authenticate a Topcoat write with the same auth module the API
/// middleware uses (design: `TOPCOAT_WRITE_PAGES_AUTH_DESIGN_2026-12-15`).
///
/// Procedures are reachable directly and bypass page/layout guards, so the
/// guard lives in every write procedure, never in a layout: missing/invalid
/// Bearer JWT -> 401.
fn require_auth(cx: &Cx) -> topcoat::Result<Claims> {
    let headers = topcoat::router::request::headers(cx);
    let token = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    let Some(token) = token else {
        return Err(unauthorized().into());
    };
    validate_token(token).map_err(|_| topcoat::Error::from(unauthorized()))
}

/// [`require_auth`] plus the same permission strings the axum extractors use:
/// no matching permission -> 403.
fn require_write(cx: &Cx, any_of: &[&str]) -> topcoat::Result<Claims> {
    let claims = require_auth(cx)?;
    if !has_any_permission(&claims, any_of) {
        return Err(forbidden().into());
    }
    Ok(claims)
}

/// Register a memory shard through the guarded write path (TC-9b).
///
/// Same store and validation as `POST /api/v1/memory/shards`; that axum
/// handler keeps its own coverage until TC-9d. The legacy UI form allows
/// operator or admin, so the guard accepts `write:jobs` or `write:all`.
#[procedure("/api/topcoat/memory/register")]
async fn memory_register(
    cx: &Cx,
    artifact_id: String,
    version: String,
    shard_id: String,
    raid_logical_name: String,
) -> topcoat::Result<String> {
    require_write(cx, &["write:jobs", "write:all"])?;
    if artifact_id.trim().is_empty() || version.trim().is_empty() {
        return Err(topcoat::Error::msg("artifact_id and version are required"));
    }
    let shard = if !shard_id.trim().is_empty() {
        MemoryShardRef {
            shard_id: MemoryShardId::new(shard_id.trim()),
            artifact_id,
            version,
            raid_logical_name: (!raid_logical_name.trim().is_empty())
                .then(|| raid_logical_name.trim().to_string()),
            seed_hints: None,
        }
    } else if !raid_logical_name.trim().is_empty() {
        memory_shard_from_raid(raid_logical_name.trim(), artifact_id, version)
    } else {
        return Err(topcoat::Error::msg(
            "shard_id or raid_logical_name is required",
        ));
    };
    let saved = MemoryShardStore::global()
        .upsert(shard)
        .map_err(|error| topcoat::Error::msg(error.to_string()))?;
    Ok(saved.shard_id.0)
}

/// Create a reward through the guarded write path (TC-9b).
///
/// Same engine call as `POST /api/v1/rewards` (`RequireWriteAll` there), so the
/// guard requires `write:all`. Args are strings because Topcoat procedures take
/// positional request values; `base_amount` and `metadata_json` are parsed here.
#[procedure("/api/topcoat/rewards/create")]
async fn reward_create(
    cx: &Cx,
    user_id: String,
    reward_type: String,
    level: String,
    base_amount: String,
    description: String,
    metadata_json: String,
) -> topcoat::Result<String> {
    require_write(cx, &["write:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    if user_id.trim().is_empty() {
        return Err(topcoat::Error::msg("user_id is required"));
    }
    let base_amount = base_amount
        .trim()
        .parse::<f64>()
        .map_err(|_| topcoat::Error::msg("base_amount must be a number"))?;
    if !base_amount.is_finite() || base_amount < 0.0 {
        return Err(topcoat::Error::msg(
            "base_amount must be a finite non-negative number",
        ));
    }
    let reward_type = serde_json::from_value::<RewardType>(serde_json::Value::String(reward_type))
        .map_err(|_| topcoat::Error::msg("unknown reward_type"))?;
    let level = serde_json::from_value::<RewardLevel>(serde_json::Value::String(level))
        .map_err(|_| topcoat::Error::msg("unknown level"))?;
    let metadata = if metadata_json.trim().is_empty() {
        HashMap::new()
    } else {
        serde_json::from_str::<HashMap<String, String>>(&metadata_json)
            .map_err(|error| topcoat::Error::msg(format!("metadata_json: {error}")))?
    };
    let reward = RewardsService::create_reward(
        &state,
        user_id.trim().to_string(),
        reward_type,
        level,
        base_amount,
        description,
        metadata,
    )
    .await;
    Ok(reward.id)
}

/// Create a job through the guarded write path (TC-9b).
///
/// Same store, scheduler and payload as `POST /api/v1/jobs`
/// (`RequireWriteJobs` there), so the guard accepts `write:jobs` or
/// `write:all`; the payload is the same JSON body the API takes.
#[procedure("/api/topcoat/jobs/create")]
async fn job_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["write:jobs", "write:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::jobs::create_job_from_json(&state, &payload_json)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Run one scheduler tick through the guarded write path (TC-9b).
///
/// Same tick as `POST /api/v1/jobs/schedule` (`RequireWriteJobs` there).
#[procedure("/api/topcoat/jobs/schedule")]
async fn job_schedule(cx: &Cx) -> topcoat::Result<String> {
    require_write(cx, &["write:jobs", "write:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::jobs::schedule_jobs_from_args(&state)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Create a VM instance through the guarded write path (TC-9b).
///
/// Same service call as `POST /api/v1/vm/instances` (`write:all` or
/// `write:vm` there), so the guard accepts the same permissions.
#[procedure("/api/topcoat/vm/create")]
async fn vm_create(cx: &Cx, name: String, isolation: String) -> topcoat::Result<String> {
    require_write(cx, &["write:all", "write:vm"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::vm::create_instance_from_args(&state, name, isolation)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Acquire a job lease through the guarded write path (TC-9b).
///
/// Same store call as `POST /api/v1/jobs/{id}/lease` (`RequireWriteJobs`).
#[procedure("/api/topcoat/jobs/lease")]
async fn job_lease(cx: &Cx, id: String, lease_owner: String) -> topcoat::Result<String> {
    require_write(cx, &["write:jobs", "write:all"])?;
    crate::network::api::jobs::acquire_lease_from_args(id, lease_owner)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Renew a job lease through the guarded write path (TC-9b).
///
/// Same store call as `POST /api/v1/jobs/{id}/lease/renew`.
#[procedure("/api/topcoat/jobs/lease/renew")]
async fn job_lease_renew(cx: &Cx, id: String, lease_epoch: String) -> topcoat::Result<String> {
    require_write(cx, &["write:jobs", "write:all"])?;
    let lease_epoch = lease_epoch
        .trim()
        .parse::<u64>()
        .map_err(|_| topcoat::Error::msg("lease_epoch must be a number"))?;
    crate::network::api::jobs::renew_lease_from_args(id, lease_epoch)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Patch a job status through the guarded write path (TC-9b).
///
/// Same store call and lease CAS as `PATCH /api/v1/jobs/{id}`.
#[procedure("/api/topcoat/jobs/patch")]
async fn job_patch(
    cx: &Cx,
    id: String,
    job_status: String,
    lease_epoch: String,
) -> topcoat::Result<String> {
    require_write(cx, &["write:jobs", "write:all"])?;
    crate::network::api::jobs::patch_job_from_args(id, job_status, lease_epoch)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Store a RAID artifact through the guarded write path (TC-9b).
///
/// The API route is auth-only today, so the procedure keeps exactly that bar
/// (no invented permission); the missing server-side checks are tracked in
/// UIX-8.1/8.2.
#[procedure("/api/topcoat/raid/artifact/create")]
async fn raid_artifact_create(cx: &Cx, name: String, data: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::raid::create_artifact_from_args(&state, name, data)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Delete a RAID artifact through the guarded write path (TC-9b).
///
/// The API route is auth-only today, so the procedure keeps exactly that
/// bar (no invented permission); the missing server-side checks are tracked
/// in UIX-8.1/8.2.
#[procedure("/api/topcoat/raid/artifact/delete")]
async fn raid_artifact_delete(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::raid::delete_artifact_from_args(&state, id)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Create an instance through the guarded write path (TC-9b).
///
/// The API route is auth-only today, so the procedure keeps exactly that bar;
/// the missing server-side checks are tracked in UIX-8.1/8.2.
#[procedure("/api/topcoat/instances/create")]
async fn instance_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::instances::create_instance_from_args(&state, payload_json)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Delete a model instance through the guarded write path (TC-9b D2).
///
/// The API route is auth-only today (`auth_middleware`), so the procedure
/// keeps exactly that bar; the missing server-side checks are tracked in
/// UIX-8.1/8.2.
#[procedure("/api/topcoat/instances/delete")]
async fn instance_delete(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::instances::delete_instance_from_args(&state, id)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Delete a VM instance through the guarded write path (TC-9b).
///
/// Same service call as `DELETE /api/v1/vm/instances/{id}` (`delete:all` or
/// `write:vm` there).
#[procedure("/api/topcoat/vm/delete")]
async fn vm_delete(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_write(cx, &["delete:all", "write:vm"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::vm::delete_instance_from_args(&state, id)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Run a VM lifecycle action through the guarded write path (TC-9b).
///
/// `action` is start, stop or restart - the same service calls as the axum
/// handlers (`write:all` or `write:vm` there).
#[procedure("/api/topcoat/vm/action")]
async fn vm_action(cx: &Cx, id: String, action: String) -> topcoat::Result<String> {
    require_write(cx, &["write:all", "write:vm"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::vm::instance_action_from_args(&state, id, action)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Register a worker through the guarded write path (TC-9b).
///
/// The API route is auth-only today (`auth_middleware`; the Admin/Operator
/// check lives in page JS), so the procedure keeps exactly that bar - no
/// invented permission. The missing server-side checks are tracked in
/// UIX-8.1/8.2.
#[procedure("/api/topcoat/workers/create")]
async fn worker_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::workers::create_worker_from_json(&state, &payload_json)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Remove a worker through the guarded write path (TC-9b).
///
/// Same auth-only bar as `DELETE /api/v1/workers/{id}`.
#[procedure("/api/topcoat/workers/delete")]
async fn worker_delete(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::workers::delete_worker_inner(&state, &id)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))?;
    Ok(id)
}

/// Install a library through the guarded write path (TC-9b).
///
/// `POST /api/v1/libraries/{name}/install` is auth-only today
/// (`auth_middleware`, no permission check), so the procedure keeps exactly
/// that bar; the missing server-side checks are tracked in UIX-8.1/8.2.
#[procedure("/api/topcoat/libs/install")]
async fn library_install(cx: &Cx, name: String, version: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    let version = if version.trim().is_empty() {
        "latest".to_string()
    } else {
        version
    };
    crate::network::api::libraries::install_library_from_args(&state, &name, &version)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Create a user through the guarded write path (TC-9b).
///
/// Same user manager and fields as `POST /api/v1/users` (`admin:all` there),
/// so the guard requires `admin:all`.
#[procedure("/api/topcoat/users/create")]
async fn user_create(
    cx: &Cx,
    username: String,
    password: String,
    role: String,
) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    crate::network::api::users::create_user_from_args(&state, username, password, role)
        .await
        .map_err(|error| topcoat::Error::msg(error.err.to_string()))
}

/// Rotate a secret (TC-9b D6e).
///
/// Same `admin:all` bar, `SecretKind::parse` and `run_rotation` as
/// `POST /api/v1/admin/secrets/rotate` in `network::api::admin`, whose
/// handler checks `check_permission(&claims, "admin:all")`.
#[procedure("/api/topcoat/secrets/rotate")]
async fn secrets_rotate(cx: &Cx, kind: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let parsed = crate::security::secret_rotation::SecretKind::parse(kind.trim())
        .ok_or_else(|| topcoat::Error::msg(format!("unknown secret kind: {kind}")))?;
    let report = crate::security::secret_rotation::run_rotation(parsed)
        .map_err(|error| topcoat::Error::msg(error.to_string()))?;
    serde_json::to_string(&report).map_err(|error| topcoat::Error::msg(error.to_string()))
}

/// Create a tenant through the guarded write path (TC-9b).
///
/// `POST /api/enterprise/tenants` is auth-only today (`auth_middleware`, no
/// permission check), so the procedure keeps exactly that bar; the missing
/// server-side checks are tracked in UIX-8.1/8.2.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/tenants/create")]
async fn tenant_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        name: String,
        config: crate::enterprise::multi_tenancy::TenantConfig,
    }
    let payload: Payload = serde_json::from_str(&payload_json)
        .map_err(|error| topcoat::Error::msg(format!("invalid tenant payload: {error}")))?;
    use crate::services::enterprise_service::TenantCreateError;
    let tenant = crate::services::enterprise_service::EnterpriseService::create_tenant(
        &state,
        payload.name,
        payload.config,
    )
    .await
    .map_err(|error| match error {
        TenantCreateError::Init(err) | TenantCreateError::Create(err) => {
            topcoat::Error::msg(err.to_string())
        }
    })?;
    serde_json::to_string(&tenant).map_err(|error| topcoat::Error::msg(error.to_string()))
}

/// Update a tenant through the guarded write path (TC-9b).
///
/// Same service call as `POST /api/enterprise/tenants/{id}`, whose handler
/// checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/tenants/update")]
async fn tenant_update(cx: &Cx, id: String, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        config: Option<crate::enterprise::multi_tenancy::TenantConfig>,
        active: Option<bool>,
    }
    let payload: Payload = serde_json::from_str(&payload_json)
        .map_err(|error| topcoat::Error::msg(format!("invalid tenant payload: {error}")))?;
    let tenant_id = uuid::Uuid::parse_str(&id)
        .map_err(|_| topcoat::Error::msg(format!("invalid tenant id (UUID expected): {id}")))?;
    let tenant = crate::services::enterprise_service::EnterpriseService::update_tenant(
        &state,
        tenant_id,
        payload.config,
        payload.active,
    )
    .await
    .map_err(|error| topcoat::Error::msg(error.to_string()))?;
    serde_json::to_string(&tenant).map_err(|error| topcoat::Error::msg(error.to_string()))
}

/// Delete a tenant through the guarded write path (TC-9b).
///
/// Same auth-only bar as `DELETE /api/enterprise/tenants/{id}`.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/tenants/delete")]
async fn tenant_delete(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_auth(cx)?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    let tenant_id = uuid::Uuid::parse_str(&id)
        .map_err(|_| topcoat::Error::msg(format!("invalid tenant id (UUID expected): {id}")))?;
    crate::services::enterprise_service::EnterpriseService::delete_tenant(&state, tenant_id)
        .await
        .map_err(|error| topcoat::Error::msg(error.to_string()))?;
    Ok(id)
}

/// Acknowledge a security advisory (TC-9b).
///
/// Same bar as `POST /api/v1/admin/security-advisories/{id}/acknowledge`:
/// auth middleware plus the handler's `admin:all` check.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/advisories/acknowledge")]
async fn advisory_acknowledge(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let id = id.trim().to_string();
    if id.is_empty() {
        return Err(topcoat::Error::msg("advisory id must not be empty"));
    }
    let acknowledged = crate::grid::galaxy_security_advisory::acknowledge_security_advisory(&id);
    Ok(format!("{id} acknowledged={acknowledged}"))
}

/// Acknowledge a monitoring alert (TC-9b).
///
/// Same service call as
/// `POST /api/enterprise/monitoring/alerts/{id}/acknowledge`, whose handler
/// checks `admin:all` or `write:monitoring`, so the guard requires either.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/monitoring/alerts/acknowledge")]
async fn monitoring_alert_acknowledge(cx: &Cx, id: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all", "write:monitoring"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    let alert_id = uuid::Uuid::parse_str(id.trim()).map_err(|_| {
        topcoat::Error::msg(format!("invalid alert id (UUID expected): {}", id.trim()))
    })?;
    crate::services::enterprise_service::EnterpriseService::acknowledge_monitoring_alert(
        &state, alert_id,
    )
    .await
    .map_err(monitoring_error)?;
    Ok(alert_id.to_string())
}

/// Create a monitoring dashboard (TC-9b).
///
/// Same service call and payload shape as
/// `POST /api/enterprise/monitoring/dashboards` (`admin:all` or
/// `write:monitoring`).
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/monitoring/dashboards/create")]
async fn monitoring_dashboard_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all", "write:monitoring"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        name: String,
        description: Option<String>,
        metrics: Vec<String>,
        layout: Option<String>,
        is_public: Option<bool>,
        tenant_id: Option<String>,
    }
    let payload: Payload = serde_json::from_str(&payload_json)
        .map_err(|error| topcoat::Error::msg(format!("invalid dashboard payload: {error}")))?;
    let input = crate::services::enterprise_service::DashboardCreateInput {
        name: payload.name,
        description: payload.description,
        metrics: payload.metrics,
        layout: payload.layout,
        is_public: payload.is_public,
        tenant_id: payload.tenant_id,
    };
    let dashboard =
        crate::services::enterprise_service::EnterpriseService::create_monitoring_dashboard(
            &state, input,
        )
        .await
        .map_err(monitoring_error)?;
    Ok(dashboard.id.to_string())
}

/// Create a monitoring alert rule (TC-9b).
///
/// Same service call and `AlertRule` payload as
/// `POST /api/enterprise/monitoring/alert-rules` (`admin:all` or
/// `write:monitoring`).
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/monitoring/alert-rules/create")]
async fn monitoring_alert_rule_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all", "write:monitoring"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    let rule: crate::enterprise::monitoring::AlertRule = serde_json::from_str(&payload_json)
        .map_err(|error| topcoat::Error::msg(format!("invalid alert rule payload: {error}")))?;
    let rule_name = rule.name.clone();
    crate::services::enterprise_service::EnterpriseService::create_monitoring_alert_rule(
        &state, rule,
    )
    .await
    .map_err(monitoring_error)?;
    Ok(rule_name)
}

/// Monitoring service errors as procedure errors (the axum handlers map
/// `Init` to 503 and `Operation` to 400/404/500 with the same messages).
#[cfg(feature = "enterprise")]
fn monitoring_error(
    error: crate::services::enterprise_service::EnterpriseMonitoringError,
) -> topcoat::Error {
    use crate::services::enterprise_service::EnterpriseMonitoringError;
    match error {
        EnterpriseMonitoringError::Init(inner) => {
            topcoat::Error::msg(format!("Monitoring manager not initialized: {inner}"))
        }
        EnterpriseMonitoringError::Operation(inner) => topcoat::Error::msg(inner.to_string()),
    }
}

/// Register an OAuth2 provider (TC-9b D6b).
///
/// Same service call as `POST /api/enterprise/security/oauth2/providers`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
/// `enabled` is accepted like the axum handler does (providers start enabled).
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/oauth2/create")]
async fn oauth2_provider_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        name: String,
        config: crate::enterprise::security::OAuth2Config,
        #[allow(dead_code)]
        enabled: Option<bool>,
    }
    let payload: Payload = serde_json::from_str(&payload_json).map_err(|error| {
        topcoat::Error::msg(format!("invalid OAuth2 provider payload: {error}"))
    })?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::register_oauth2_provider(
        &state,
        payload.name.clone(),
        payload.config,
    )
    .await
    .map_err(|error| match error {
        EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
            topcoat::Error::msg(err.to_string())
        }
    })?;
    Ok(format!("OAuth2 provider registered: {}", payload.name))
}

/// Update an OAuth2 provider (TC-9b D6b).
///
/// Same service call as `PUT /api/enterprise/security/oauth2/providers/{name}`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/oauth2/update")]
async fn oauth2_provider_update(
    cx: &Cx,
    name: String,
    payload_json: String,
) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        config: Option<crate::enterprise::security::OAuth2Config>,
        enabled: Option<bool>,
    }
    let payload: Payload = serde_json::from_str(&payload_json).map_err(|error| {
        topcoat::Error::msg(format!("invalid OAuth2 provider payload: {error}"))
    })?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::update_oauth2_provider(
        &state,
        name.clone(),
        payload.config,
        payload.enabled,
    )
    .await
    .map_err(|error| match error {
        EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
            topcoat::Error::msg(err.to_string())
        }
    })?;
    Ok(format!("OAuth2 provider updated: {name}"))
}

/// Delete an OAuth2 provider (TC-9b D6b).
///
/// Same service call as `DELETE /api/enterprise/security/oauth2/providers/{name}`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/oauth2/delete")]
async fn oauth2_provider_delete(cx: &Cx, name: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::delete_oauth2_provider(&state, &name)
        .await
        .map_err(|error| match error {
            EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
                topcoat::Error::msg(err.to_string())
            }
        })?;
    Ok(format!("OAuth2 provider deleted: {name}"))
}

/// Register a SAML provider (TC-9b D6c).
///
/// Same service call as `POST /api/enterprise/security/saml/providers`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
/// `enabled` is accepted like the axum handler does (providers start enabled).
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/saml/create")]
async fn saml_provider_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        name: String,
        config: crate::enterprise::security::SamlConfig,
        #[allow(dead_code)]
        enabled: Option<bool>,
    }
    let payload: Payload = serde_json::from_str(&payload_json)
        .map_err(|error| topcoat::Error::msg(format!("invalid SAML provider payload: {error}")))?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::register_saml_provider(
        &state,
        payload.name.clone(),
        payload.config,
    )
    .await
    .map_err(|error| match error {
        EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
            topcoat::Error::msg(err.to_string())
        }
    })?;
    Ok(format!("SAML provider registered: {}", payload.name))
}

/// Update a SAML provider (TC-9b D6c).
///
/// Same service call as `PUT /api/enterprise/security/saml/providers/{name}`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/saml/update")]
async fn saml_provider_update(
    cx: &Cx,
    name: String,
    payload_json: String,
) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        config: Option<crate::enterprise::security::SamlConfig>,
        enabled: Option<bool>,
    }
    let payload: Payload = serde_json::from_str(&payload_json)
        .map_err(|error| topcoat::Error::msg(format!("invalid SAML provider payload: {error}")))?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::update_saml_provider(
        &state,
        name.clone(),
        payload.config,
        payload.enabled,
    )
    .await
    .map_err(|error| match error {
        EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
            topcoat::Error::msg(err.to_string())
        }
    })?;
    Ok(format!("SAML provider updated: {name}"))
}

/// Delete a SAML provider (TC-9b D6c).
///
/// Same service call as `DELETE /api/enterprise/security/saml/providers/{name}`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/saml/delete")]
async fn saml_provider_delete(cx: &Cx, name: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::delete_saml_provider(&state, &name)
        .await
        .map_err(|error| match error {
            EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
                topcoat::Error::msg(err.to_string())
            }
        })?;
    Ok(format!("SAML provider deleted: {name}"))
}

/// Create a security policy (TC-9b D6d).
///
/// Same payload contract as `POST /api/enterprise/security/policies`
/// (`SecurityPolicyCreateRequest` carries `name` plus `policy`), whose axum
/// handler checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/policies/create")]
async fn security_policy_create(cx: &Cx, payload_json: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    #[derive(serde::Deserialize)]
    struct Payload {
        #[allow(dead_code)]
        name: String,
        policy: crate::enterprise::security::SecurityPolicy,
    }
    let payload: Payload = serde_json::from_str(&payload_json).map_err(|error| {
        topcoat::Error::msg(format!("invalid security policy payload: {error}"))
    })?;
    let name = payload.policy.name.clone();
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::create_security_policy(
        &state,
        payload.policy,
    )
    .await
    .map_err(|error| match error {
        EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
            topcoat::Error::msg(err.to_string())
        }
    })?;
    Ok(format!("Security policy created: {name}"))
}

/// Update a security policy (TC-9b D6d).
///
/// Same flat `SecurityPolicy` body plus path name check as
/// `PUT /api/enterprise/security/policies/{name}`, whose axum handler checks
/// `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/policies/update")]
async fn security_policy_update(
    cx: &Cx,
    name: String,
    policy_json: String,
) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    let policy: crate::enterprise::security::SecurityPolicy = serde_json::from_str(&policy_json)
        .map_err(|error| {
            topcoat::Error::msg(format!("invalid security policy payload: {error}"))
        })?;
    if policy.name != name {
        return Err(topcoat::Error::msg(format!(
            "policy name in body '{}' does not match path parameter '{name}'",
            policy.name
        )));
    }
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::update_security_policy(&state, policy)
        .await
        .map_err(|error| match error {
            EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
                topcoat::Error::msg(err.to_string())
            }
        })?;
    Ok(format!("Security policy updated: {name}"))
}

/// Delete a security policy (TC-9b D6d).
///
/// Same service call as `DELETE /api/enterprise/security/policies/{name}`,
/// whose handler checks `admin:all`, so the guard requires `admin:all` too.
#[cfg(feature = "enterprise")]
#[procedure("/api/topcoat/security/policies/delete")]
async fn security_policy_delete(cx: &Cx, name: String) -> topcoat::Result<String> {
    require_write(cx, &["admin:all"])?;
    let state = try_context::<ApiContext>(cx)
        .cloned()
        .ok_or_else(|| topcoat::Error::msg("no ApiContext in context"))?;
    use crate::services::enterprise_service::EnterpriseSecurityError;
    crate::services::enterprise_service::EnterpriseService::delete_security_policy(&state, &name)
        .await
        .map_err(|error| match error {
            EnterpriseSecurityError::Init(err) | EnterpriseSecurityError::Operation(err) => {
                topcoat::Error::msg(err.to_string())
            }
        })?;
    Ok(format!("Security policy deleted: {name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Serves the shell on an ephemeral loopback port with a marker axum app.
    async fn serve(state: Option<ApiContext>) -> String {
        let app =
            axum::Router::new().route("/marker", axum::routing::get(|| async { "axum-marker" }));
        let router = topcoat_router(app, state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            topcoat::serve(listener, router).await.unwrap();
        });
        // Give the spawned server a moment to accept.
        for _ in 0..50 {
            if tokio::net::TcpStream::connect(addr).await.is_ok() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn migrated_pages_answer_200_and_fallbacks_reach_axum() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        for path in MIGRATED_PAGES {
            let r = client
                .get(format!("{base}{path}"))
                .send()
                .await
                .unwrap_or_else(|e| panic!("{path}: {e}"));
            assert_eq!(r.status(), reqwest::StatusCode::OK, "{path}");
            let body = r.text().await.unwrap();
            // The poll pages render into a `data` div; the static help page
            // has no wire to poll.
            if *path != "/ui/help" {
                assert!(body.contains("id=\"data\""), "{path} lost its data div");
            }
        }
        // Everything else still reaches the axum app through the catch-all.
        let r = client.get(format!("{base}/marker")).send().await.unwrap();
        assert_eq!(r.status(), reqwest::StatusCode::OK);
        assert_eq!(r.text().await.unwrap(), "axum-marker");
    }

    /// TC-9b: the admin dashboard page polls every overview wire the legacy
    /// dashboard loaded (read-only, token-aware).
    #[tokio::test]
    async fn admin_dashboard_polls_the_overview_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/v1/admin/overview",
            "/api/enterprise/monitoring/alerts",
            "/api/enterprise/audit/events",
            "/api/enterprise/monitoring/metrics",
            "/api/v1/ops/ratio96",
            "/api/v1/gpu-limits",
            "/api/v1/debug/ui-migration",
            "ratio96-store-badge",
        ] {
            assert!(body.contains(marker), "dashboard lost {marker}");
        }
    }

    /// TC-9b: the audit page keeps the legacy filters and store badge wires.
    #[tokio::test]
    async fn admin_audit_page_keeps_filters_and_store_wire() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/audit"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/enterprise/audit/events",
            "min_level",
            "start_time",
            "end_time",
            "/api/enterprise/audit/store",
            "audit-store-badge",
            "audit-level",
        ] {
            assert!(body.contains(marker), "audit page lost {marker}");
        }
    }

    /// TC-9b: the tenant page keeps the legacy list/store wires and reaches
    /// the guarded action endpoints.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_tenants_page_keeps_legacy_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/tenants"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/enterprise/tenants/store",
            "/api/enterprise/tenants",
            "/api/topcoat/tenants/create",
            "/api/topcoat/tenants/update",
            "/api/topcoat/tenants/delete",
            "tenant-store-badge",
            "tenant-create-form",
            "tenant-edit-form",
        ] {
            assert!(body.contains(marker), "tenants page lost {marker}");
        }
    }

    /// TC-9b: the AI/ML page is honest about the feature state - live wires
    /// only with `ml`, otherwise the not-mounted note and no API calls.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_ai_ml_page_is_honest_about_feature_state() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/ai-ml"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        if cfg!(feature = "ml") {
            for marker in [
                "/api/enterprise/ai-ml/status",
                "/api/enterprise/ai-ml/optimization",
                "/api/enterprise/ai-ml/automl",
                "/api/enterprise/ai-ml/federated",
                "/api/enterprise/ai-ml/pipeline",
            ] {
                assert!(body.contains(marker), "ai-ml page lost {marker}");
            }
        } else {
            assert!(body.contains("does not include the ml feature"));
            assert!(!body.contains("/api/enterprise/ai-ml/"));
        }
    }

    /// TC-9b: the Telegram seats page keeps the read-only seat wire.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_telegram_seats_page_keeps_the_seat_wire() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/telegram-seats"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(body.contains("/api/v1/grid/telegram-seats"));
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b: the seed inventory page keeps the read-only inventory wire.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_seed_inventory_page_keeps_the_inventory_wire() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/seed-inventory"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(body.contains("/api/v1/grid/seed-inventory"));
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b: the advisories page lists the stub wire and the acknowledge
    /// procedure keeps the `admin:all` bar.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_security_advisories_page_and_ack_bar() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;

        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/security-advisories"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(body.contains("/api/v1/admin/security-advisories"));
        assert!(body.contains("/api/topcoat/advisories/acknowledge"));
        assert!(body.contains("id=\"data\""));

        let url = format!("{base}/api/topcoat/advisories/acknowledge");
        let args = serde_json::json!(["CVE-2026-0001"]).to_string();
        // No Authorization header -> 401.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);
        // Viewer holds no admin:all -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        // Admin -> acknowledged.
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::OK);
    }

    /// TC-9b: the grid verification page keeps both read-only wires.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_grid_verification_page_keeps_both_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/grid-verification"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(body.contains("/api/v1/grid/verification-checker/tasks"));
        assert!(body.contains("/api/v1/grid/verification-metrics"));
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b: the replication/pricing page keeps both read-only counters.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_grid_replication_pricing_page_keeps_both_counters() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/grid-replication-pricing"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(body.contains("/api/v1/grid/replication-metrics"));
        assert!(body.contains("/api/v1/grid/pricing-metrics"));
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b: the payout batch page keeps the four read-only wires.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_payout_batch_page_keeps_four_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/payout-batch"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/v1/grid/payout-batch/history?limit=5",
            "/api/v1/grid/settlement-metrics",
            "/api/v1/grid/trust-metrics",
        ] {
            assert!(body.contains(marker), "payout page lost {marker}");
        }
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b: the network profiles page keeps the list and upsert wires.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_network_profiles_page_keeps_list_and_upsert() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/network-profiles"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(body.contains("/api/v1/grid/network-profiles"));
        assert!(body.contains("network-profile-upsert-form"));
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b: the admin VM page reuses the guarded VM procedures.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_vm_page_reuses_the_vm_procedures() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/vm"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/v1/vm/instances",
            "/api/topcoat/vm/create",
            "/api/topcoat/vm/delete",
            "/api/topcoat/vm/action",
        ] {
            assert!(body.contains(marker), "admin vm page lost {marker}");
        }
        assert!(body.contains("id=\"data\""));
    }

    /// TC-9b: the monitoring page keeps the legacy store badge, metric,
    /// alert, dashboard and alert-rule wires plus both create forms, and
    /// the three write procedures keep the axum `admin:all` /
    /// `write:monitoring` bar (401 without a token, 403 for viewer, admin
    /// creates and acknowledges a real triggered alert).
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_monitoring_page_and_procedures_keep_the_axum_bars() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/monitoring"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "monitoring-store-badge",
            "/api/enterprise/monitoring/store",
            "/api/enterprise/monitoring/metrics?metric=",
            "/api/enterprise/monitoring/alerts?acknowledged=false&limit=20",
            "wire && wire.mode",
            "/api/enterprise/monitoring/dashboards",
            "/api/enterprise/monitoring/alert-rules",
            "/api/enterprise/ai-ml/pipeline/demo",
            "/api/topcoat/monitoring/alerts/acknowledge",
            "/api/topcoat/monitoring/dashboards/create",
            "/api/topcoat/monitoring/alert-rules/create",
            "createDashboardForm",
            "createAlertRuleForm",
            "ml-demo-btn",
            "data-alert-ack",
        ] {
            assert!(body.contains(marker), "monitoring page lost {marker}");
        }

        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let suffix = std::process::id();
        let dashboard_name = format!("tc9b-dashboard-{suffix}");
        let rule_name = format!("tc9b-rule-{suffix}");
        let metric = format!("tc9b_metric_{suffix}");

        // Dashboard create: 401 / 403 / admin ok with the legacy payload.
        let dashboard_url = format!("{base}/api/topcoat/monitoring/dashboards/create");
        let dashboard_payload = serde_json::json!({
            "name": dashboard_name,
            "description": "TC-9b dashboard",
            "metrics": ["cpu_usage", "memory_usage"],
            "layout": null,
            "is_public": true
        });
        let dashboard_args = serde_json::json!([dashboard_payload.to_string()]).to_string();
        let response = client
            .post(&dashboard_url)
            .header("content-type", "application/json")
            .body(dashboard_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);
        let response = client
            .post(&dashboard_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(dashboard_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&dashboard_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(dashboard_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let dashboards = state
            .enterprise_monitoring_manager
            .list_dashboards(None)
            .await
            .unwrap();
        let stored = dashboards
            .iter()
            .find(|dashboard| dashboard.name == dashboard_name)
            .expect("created dashboard stored");
        assert_eq!(stored.metrics, vec!["cpu_usage", "memory_usage"]);
        assert!(stored.is_public);

        // Alert rule create: viewer 403, admin ok with the legacy payload.
        let rule_url = format!("{base}/api/topcoat/monitoring/alert-rules/create");
        let rule_payload = serde_json::json!({
            "name": rule_name,
            "metric": metric,
            "threshold": 1.0,
            "operator": ">",
            "severity": "Warning",
            "enabled": true
        });
        let rule_args = serde_json::json!([rule_payload.to_string()]).to_string();
        let response = client
            .post(&rule_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(rule_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&rule_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(rule_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let rules = state
            .enterprise_monitoring_manager
            .list_alert_rules()
            .await
            .unwrap();
        assert!(rules.iter().any(|rule| rule.name == rule_name));

        // Trigger a real alert through the manager, then acknowledge it:
        // viewer 403, admin ok, acknowledged state stored.
        state
            .enterprise_monitoring_manager
            .record_metric(crate::enterprise::monitoring::MetricDataPoint {
                timestamp: crate::core::time::now(),
                metric: metric.clone(),
                value: 99.0,
                tags: std::collections::HashMap::new(),
                tenant_id: None,
            })
            .await
            .unwrap();
        let alerts = state
            .enterprise_monitoring_manager
            .get_active_alerts(None, None, Some(false))
            .await
            .unwrap();
        let alert = alerts
            .iter()
            .find(|alert| alert.metric == metric)
            .expect("rule triggered an alert");
        let ack_url = format!("{base}/api/topcoat/monitoring/alerts/acknowledge");
        let ack_args = serde_json::json!([alert.id.to_string()]).to_string();
        let response = client
            .post(&ack_url)
            .header("content-type", "application/json")
            .body(ack_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);
        let response = client
            .post(&ack_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(ack_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&ack_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(ack_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let alerts = state
            .enterprise_monitoring_manager
            .get_active_alerts(None, None, Some(true))
            .await
            .unwrap();
        assert!(alerts
            .iter()
            .any(|alert| alert.metric == metric && alert.acknowledged));

        // Invalid alert id is rejected, not acknowledged.
        let bad_args = serde_json::json!(["not-a-uuid"]).to_string();
        let response = client
            .post(&ack_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(bad_args)
            .send()
            .await
            .unwrap();
        assert!(!response.status().is_success());
    }

    /// TC-9b D6a: the admin security page keeps the two store badges, four
    /// tabs and every read-only wire from the legacy page.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn admin_security_page_keeps_shell_and_read_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/security"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/enterprise/security/sso/store",
            "/api/enterprise/policy/store",
            "/api/enterprise/security/oauth2/providers",
            "/api/enterprise/security/saml/providers",
            "/api/enterprise/security/policies",
            "/api/v1/admin/secrets/rotation",
            "sso-store-badge",
            "policy-store-badge",
            "data-security-tab=\"oauth2\"",
            "data-security-tab=\"saml\"",
            "data-security-tab=\"policies\"",
            "data-security-tab=\"rotation\"",
            "security-content",
            "/api/topcoat/security/oauth2/create",
            "/api/topcoat/security/oauth2/update",
            "/api/topcoat/security/oauth2/delete",
            "data-security-action",
            "security-oauth2-form",
            "oauth2-mode",
            "oauth2-client-secret",
            "oauth2-enabled",
            "/api/topcoat/security/saml/create",
            "/api/topcoat/security/saml/update",
            "/api/topcoat/security/saml/delete",
            "security-saml-form",
            "saml-mode",
            "saml-certificate",
            "saml-attribute-mapping",
            "saml-enabled",
            "/api/topcoat/security/policies/create",
            "/api/topcoat/security/policies/update",
            "/api/topcoat/security/policies/delete",
            "security-policy-form",
            "policy-mode",
            "policy-ip-ranges",
            "policy-require-mfa",
            "policy-session-timeout",
            "policy-max-failed-attempts",
            "/api/topcoat/secrets/rotate",
            "securityRotation",
            "rotation-rotate",
            "rotation-refresh",
            "dataset.kind",
        ] {
            assert!(body.contains(marker), "admin security page lost {marker}");
        }
        assert!(body.contains("wireRenderTable"));
        assert!(body.contains("wireLoadInto"));
    }

    /// TC-9b D6b: OAuth2 create/update/delete procedures keep the axum
    /// `admin:all` bar (401 without a token, 403 for viewer, admin passes)
    /// and mutate the security manager.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn oauth2_procedures_keep_the_axum_bars() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let name = format!("tc9b-oauth2-{}", std::process::id());
        let create_url = format!("{base}/api/topcoat/security/oauth2/create");
        let create_args = serde_json::json!([serde_json::json!({
            "name": name.clone(),
            "config": {
                "client_id": "tc9b-client",
                "client_secret": "tc9b-secret",
                "authorization_url": "https://example.invalid/auth",
                "token_url": "https://example.invalid/token",
                "redirect_uri": "https://example.invalid/callback",
                "scopes": ["openid"]
            },
            "enabled": true
        })
        .to_string()])
        .to_string();

        // No Authorization header -> 401.
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Viewer lacks admin:all -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Admin registers the provider.
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(create_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .security_manager
            .get_oauth2_provider(&name)
            .await
            .unwrap()
            .expect("registered provider stored");
        assert_eq!(stored.config.client_id, "tc9b-client");

        // Update: viewer 403, admin updates the flag.
        let update_url = format!("{base}/api/topcoat/security/oauth2/update");
        let update_args = serde_json::json!([
            name.clone(),
            serde_json::json!({ "enabled": false }).to_string()
        ])
        .to_string();
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(update_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(update_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .security_manager
            .get_oauth2_provider(&name)
            .await
            .unwrap()
            .expect("updated provider stored");
        assert!(!stored.enabled);

        // Delete: viewer 403, admin removes it.
        let delete_url = format!("{base}/api/topcoat/security/oauth2/delete");
        let delete_args = serde_json::json!([name.clone()]).to_string();
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(delete_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(delete_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        assert!(state
            .security_manager
            .get_oauth2_provider(&name)
            .await
            .unwrap()
            .is_none());
    }

    /// TC-9b D6c: SAML create/update/delete procedures keep the axum
    /// `admin:all` bar (401 without a token, 403 for viewer, admin passes)
    /// and mutate the security manager.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn saml_procedures_keep_the_axum_bars() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let name = format!("tc9b-saml-{}", std::process::id());
        let create_url = format!("{base}/api/topcoat/security/saml/create");
        let create_args = serde_json::json!([serde_json::json!({
            "name": name.clone(),
            "config": {
                "entity_id": "https://idp.example.invalid/entity",
                "sso_url": "https://idp.example.invalid/sso",
                "slo_url": null,
                "certificate": "tc9b-certificate",
                "attribute_mapping": { "email": "mail" }
            },
            "enabled": true
        })
        .to_string()])
        .to_string();

        // No Authorization header -> 401.
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Viewer lacks admin:all -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Admin registers the provider.
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(create_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .security_manager
            .get_saml_provider(&name)
            .await
            .unwrap()
            .expect("registered SAML provider stored");
        assert_eq!(
            stored.config.entity_id,
            "https://idp.example.invalid/entity"
        );
        assert_eq!(
            stored
                .config
                .attribute_mapping
                .get("email")
                .map(String::as_str),
            Some("mail")
        );

        // Update: viewer 403, admin updates the flag.
        let update_url = format!("{base}/api/topcoat/security/saml/update");
        let update_args = serde_json::json!([
            name.clone(),
            serde_json::json!({ "enabled": false }).to_string()
        ])
        .to_string();
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(update_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(update_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .security_manager
            .get_saml_provider(&name)
            .await
            .unwrap()
            .expect("updated SAML provider stored");
        assert!(!stored.enabled);

        // Delete: viewer 403, admin removes it.
        let delete_url = format!("{base}/api/topcoat/security/saml/delete");
        let delete_args = serde_json::json!([name.clone()]).to_string();
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(delete_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(delete_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        assert!(state
            .security_manager
            .get_saml_provider(&name)
            .await
            .unwrap()
            .is_none());
    }

    /// TC-9b D6d: security policy create/update/delete procedures keep the
    /// axum `admin:all` bar (401 without a token, 403 for viewer, admin
    /// passes), use the handler payload shapes and mutate the manager.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn policies_procedures_keep_the_axum_bars() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let name = format!("tc9b-policy-{}", std::process::id());
        let create_url = format!("{base}/api/topcoat/security/policies/create");
        let create_payload = serde_json::json!({
            "name": name.clone(),
            "policy": {
                "name": name.clone(),
                "description": "TC-9b policy",
                "allowed_ip_ranges": ["10.0.0.0/8"],
                "require_mfa": false,
                "session_timeout": 3600,
                "max_failed_attempts": 5
            }
        });
        let create_args = serde_json::json!([create_payload.to_string()]).to_string();

        // No Authorization header -> 401.
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Viewer lacks admin:all -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Admin creates the policy (axum create shape: name + policy).
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(create_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .security_manager
            .get_security_policy(&name)
            .await
            .unwrap()
            .expect("created policy stored");
        assert_eq!(stored.allowed_ip_ranges, vec!["10.0.0.0/8".to_string()]);
        assert!(!stored.require_mfa);

        // Update: viewer 403; admin flat SecurityPolicy body updates it.
        let update_url = format!("{base}/api/topcoat/security/policies/update");
        let updated = serde_json::json!({
            "name": name.clone(),
            "description": "TC-9b policy updated",
            "allowed_ip_ranges": ["192.168.1.0/24"],
            "require_mfa": true,
            "session_timeout": 1800,
            "max_failed_attempts": 3
        });
        let update_args = serde_json::json!([name.clone(), updated.to_string()]).to_string();
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(update_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(update_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .security_manager
            .get_security_policy(&name)
            .await
            .unwrap()
            .expect("updated policy stored");
        assert_eq!(stored.description, "TC-9b policy updated");
        assert!(stored.require_mfa);
        assert_eq!(stored.session_timeout, 1800);

        // Name-vs-path mismatch is rejected without mutating (axum 400 check).
        let mismatch_policy = serde_json::json!({
            "name": "other-policy",
            "description": "must not apply",
            "allowed_ip_ranges": [],
            "require_mfa": false,
            "session_timeout": 60,
            "max_failed_attempts": 1
        });
        let mismatch = serde_json::json!([name.clone(), mismatch_policy.to_string()]).to_string();
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(mismatch)
            .send()
            .await
            .unwrap();
        assert!(!response.status().is_success());
        let stored = state
            .security_manager
            .get_security_policy(&name)
            .await
            .unwrap()
            .expect("policy still stored");
        assert_eq!(stored.description, "TC-9b policy updated");

        // Delete: viewer 403, admin removes it.
        let delete_url = format!("{base}/api/topcoat/security/policies/delete");
        let delete_args = serde_json::json!([name.clone()]).to_string();
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(delete_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(delete_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        assert!(state
            .security_manager
            .get_security_policy(&name)
            .await
            .unwrap()
            .is_none());
    }

    /// TC-9b D6e: the secret rotation procedure keeps the axum `admin:all`
    /// bar (401 without token, 403 for viewer, admin rotates), parses the
    /// same `{kind}` argument as `POST /api/v1/admin/secrets/rotate` and
    /// returns the rotation report.
    #[tokio::test]
    async fn secrets_rotate_procedure_keeps_the_axum_bar() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;

        let base = serve(None).await;
        let client = reqwest::Client::new();
        let url = format!("{base}/api/topcoat/secrets/rotate");
        let args = serde_json::json!(["jwt"]).to_string();

        // No Authorization header -> 401.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Viewer lacks admin:all -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Unknown kind is rejected like the axum handler.
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(serde_json::json!(["not-a-secret"]).to_string())
            .send()
            .await
            .unwrap();
        assert!(!response.status().is_success());

        // Admin rotates the JWT secret and receives the rotation report.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        // Topcoat serializes the String return as a JSON string; unwrap it to
        // the report object when present.
        let encoded: serde_json::Value = serde_json::from_str(&body).expect("response json");
        let report: serde_json::Value = match &encoded {
            serde_json::Value::String(inner) => {
                serde_json::from_str(inner).expect("rotation report json")
            }
            _ => encoded,
        };
        assert_eq!(report["kind"], "jwt", "raw body: {body}");
        assert_eq!(report["success"], true, "raw body: {body}");
        assert!(
            report["hooks"]
                .as_array()
                .is_some_and(|hooks| !hooks.is_empty()),
            "rotation report carries hook results: {body}"
        );
    }

    /// TC-9b D2: the admin instances page renders a table with row actions
    /// and wires create/preview/delete.
    #[tokio::test]
    async fn admin_instances_page_has_row_actions_and_wires() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let body = client
            .get(format!("{base}/admin/instances"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        for marker in [
            "/api/v1/instance",
            "/api/v1/instance/previews?model_id=",
            "/api/topcoat/instances/create",
            "/api/topcoat/instances/delete",
            "data-instance-view",
            "data-instance-delete",
            "instance-create-form",
        ] {
            assert!(body.contains(marker), "admin instances page lost {marker}");
        }
        assert!(body.contains("id=\"data\""));
        assert!(body.contains("wireRenderTable"));
    }

    /// TC-9b D2: the instance delete procedure keeps the axum auth bar.
    #[tokio::test]
    async fn instance_delete_requires_auth() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        let response = client
            .post(format!("{base}/api/topcoat/instances/delete"))
            .header("content-type", "application/json")
            .body(serde_json::json!(["missing-instance"]).to_string())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);
    }

    /// TC-9b D1: every read-only snapshot page renders wire data through the
    /// shared table renderer instead of dumping raw JSON into a `<pre>`.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn wires_script_renders_tables_not_raw_json() {
        let base = serve(None).await;
        let client = reqwest::Client::new();
        for path in [
            "/admin/telegram-seats",
            "/admin/seed-inventory",
            "/admin/security-advisories",
            "/admin/grid-verification",
            "/admin/grid-replication-pricing",
            "/admin/payout-batch",
        ] {
            let body = client
                .get(format!("{base}{path}"))
                .send()
                .await
                .unwrap()
                .text()
                .await
                .unwrap();
            assert!(
                body.contains("wireRenderTable") && body.contains("createElement('table')"),
                "{path} does not render wire data as a table"
            );
            assert!(
                body.contains("wireCell('th'") && body.contains("wireCell('td'"),
                "{path} lost the table head/body cells"
            );
            assert!(
                !body.contains("JSON.stringify(JSON.parse(text), null, 2)"),
                "{path} still dumps raw JSON"
            );
        }
    }

    /// TC-9b: tenant procedures keep the axum bars - create/delete are
    /// auth-only, update requires `admin:all`.
    #[cfg(feature = "enterprise")]
    #[tokio::test]
    async fn tenant_procedures_keep_the_axum_bars() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let name = format!("tc9b-tenant-{}", std::process::id());
        let create_args = serde_json::json!([serde_json::json!({
            "name": name.clone(),
            "config": { "max_workers": 2, "active": true }
        })
        .to_string()])
        .to_string();
        let create_url = format!("{base}/api/topcoat/tenants/create");

        // No Authorization header -> 401.
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .body(create_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Auth-only bar: a viewer may create, exactly like the axum route.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(create_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let tenants = state.tenant_manager.list_tenants().await.unwrap();
        let id = tenants
            .iter()
            .find(|tenant| tenant.name == name)
            .expect("created tenant listed")
            .id
            .to_string();

        // Update keeps the handler's admin:all check -> viewer 403.
        let update_url = format!("{base}/api/topcoat/tenants/update");
        let update_args = serde_json::json!([
            id.clone(),
            serde_json::json!({ "active": false }).to_string()
        ])
        .to_string();
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(update_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&update_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(update_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");

        // Delete is auth-only: the admin token passes.
        let response = client
            .post(format!("{base}/api/topcoat/tenants/delete"))
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(serde_json::json!([id]).to_string())
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
    }

    /// TC-9b: the write procedure fails closed (401/403) and the allowed
    /// role performs the mutation.
    #[tokio::test]
    async fn memory_register_guards_write_and_mutates() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;

        let base = serve(None).await;
        let client = reqwest::Client::new();
        let shard_id = format!("tc9b-shard-{}", std::process::id());
        let args = format!("[\"artifact-a\",\"1.0\",\"{shard_id}\",\"\"]");
        let url = format!("{base}/api/topcoat/memory/register");

        // No Authorization header -> 401, no mutation.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Viewer holds no write permission -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Operator holds write:jobs (the legacy form allowed operator) -> stored.
        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::OK);
        let listed = MemoryShardStore::global().list().unwrap();
        assert!(listed.iter().any(|shard| shard.shard_id.0 == shard_id));
    }

    /// TC-9b: the rewards write procedure requires `write:all`, fails closed,
    /// and the admin case reaches the real rewards engine through the context.
    #[tokio::test]
    async fn reward_create_requires_admin_and_creates() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let user_id = format!("tc9b-user-{}", std::process::id());
        let args =
            format!("[\"{user_id}\",\"Performance\",\"Gold\",\"10.0\",\"tc9b reward\",\"{{}}\"]");
        let url = format!("{base}/api/topcoat/rewards/create");

        // No Authorization header -> 401, no mutation.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Operator holds write:jobs but not write:all -> 403.
        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Admin holds write:all -> the reward is created in the engine.
        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::OK);
        let created = RewardsService::user_rewards(&state, &user_id).await;
        assert_eq!(created.len(), 1);
        assert_eq!(created[0].user_id, user_id);
    }

    /// TC-9b: the jobs write procedure keeps the API guard semantics and
    /// stores the job through the shared create path.
    #[tokio::test]
    async fn job_create_guards_write_and_stores() {
        use crate::core::user_manager::UserRole;
        use crate::job::JobStore;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let payload = "{\"kind\":\"inference\",\"priority\":1}";
        let args = format!("[{}]", serde_json::Value::String(payload.to_string()));
        let url = format!("{base}/api/topcoat/jobs/create");

        // No Authorization header -> 401, no job.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Viewer holds no write permission -> 403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        // Operator holds write:jobs -> the job lands in the shared store.
        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let id: String = serde_json::from_str(&body).unwrap_or_else(|_| body.clone());
        assert!(
            JobStore::global().get(&id).unwrap().is_some(),
            "body: {body}"
        );
    }

    /// TC-9b: the users write procedure requires admin:all and creates.
    #[tokio::test]
    async fn user_create_requires_admin_and_creates() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state.clone())).await;
        let client = reqwest::Client::new();
        let username = format!("tc9b-user-{}", std::process::id());
        let args = format!("[\"{username}\",\"secret-pass\",\"Viewer\"]");
        let url = format!("{base}/api/topcoat/users/create");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = state
            .user_manager
            .get_user_by_username(&username)
            .await
            .unwrap();
        assert!(stored.is_some());
    }

    /// TC-9b: the workers create/delete procedures keep the API's auth-only
    /// bar (the Admin/Operator check is page JS, not server-side).
    #[tokio::test]
    async fn worker_procedures_keep_the_auth_only_bar() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let create_url = format!("{base}/api/topcoat/workers/create");
        // Invalid id: validation runs before the pool is touched, so the
        // status shows how far the request got.
        let payload = serde_json::json!({ "worker_id": "bad id!" }).to_string();
        let args = format!("[{}]", serde_json::Value::String(payload));

        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Auth-only: a Viewer token passes the guard and reaches the shared
        // validation (Topcoat maps procedure errors to 500, the codebase
        // convention) - it must never be 401/403 (no invented role gate).
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        assert!(
            code != reqwest::StatusCode::UNAUTHORIZED && code != reqwest::StatusCode::FORBIDDEN,
            "auth-only bar must pass a Viewer token, got {code}"
        );

        // Delete keeps the same bar: no token 401, token never 401/403.
        let delete_url = format!("{base}/api/topcoat/workers/delete");
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .body("[\"no-such-worker\"]")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);
        let response = client
            .post(&delete_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body("[\"no-such-worker\"]")
            .send()
            .await
            .unwrap();
        let code = response.status();
        assert!(
            code != reqwest::StatusCode::UNAUTHORIZED && code != reqwest::StatusCode::FORBIDDEN,
            "auth-only bar must pass a Viewer token, got {code}"
        );
    }

    /// TC-9b: the libs install procedure keeps the API's auth-only bar.
    #[tokio::test]
    async fn library_install_procedure_is_auth_only() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let url = format!("{base}/api/topcoat/libs/install");

        // No Authorization header -> 401.
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body("[\"fixture-lib\",\"latest\"]")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Auth-only bar: a Viewer token passes the guard (no library manager
        // in the bare test state, so the service fails - never 401/403).
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body("[\"fixture-lib\",\"latest\"]")
            .send()
            .await
            .unwrap();
        let code = response.status();
        assert!(
            code != reqwest::StatusCode::UNAUTHORIZED && code != reqwest::StatusCode::FORBIDDEN,
            "auth-only bar must pass a Viewer token, got {code}"
        );
    }

    /// TC-9b: the raid artifact delete procedure keeps the API's auth-only bar.
    #[tokio::test]
    async fn raid_artifact_delete_procedure_is_auth_only() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let url = format!("{base}/api/topcoat/raid/artifact/delete");
        let args = "[\"00000000-0000-0000-0000-000000000000\"]";

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Auth-only bar: the Viewer token passes the guard; the RAID service
        // outcome (no manager in the bare test state) is never 401/403.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        assert!(
            code != reqwest::StatusCode::UNAUTHORIZED && code != reqwest::StatusCode::FORBIDDEN,
            "auth-only bar must pass a Viewer token, got {code}"
        );
    }

    /// TC-9b: the scheduler procedure keeps the jobs guard and runs a tick.
    #[tokio::test]
    async fn job_schedule_guards_write() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let url = format!("{base}/api/topcoat/jobs/schedule");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body("[]")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body("[]")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body("[]")
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        assert!(body.contains("scheduled="), "body: {body}");
    }

    /// TC-9b: the VM create procedure keeps the `write:vm`/`write:all` guard
    /// and stores the instance in the attached manager.
    #[cfg(feature = "test-utils")]
    #[tokio::test]
    async fn vm_create_guards_write_and_stores() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let manager = Arc::new(crate::vm::VmManager::new());
        state.attach_vm_manager_for_test(manager.clone()).unwrap();
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let args = "[\"tc9b-vm\",\"ProcessSandbox\"]";
        let url = format!("{base}/api/topcoat/vm/create");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Operator holds write:jobs/workers/models but not write:vm -> 403.
        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let listed = manager.list_instances().await;
        assert!(listed.iter().any(|instance| instance.name == "tc9b-vm"));
    }

    /// TC-9b: the lease procedures keep the jobs guard and drive the store.
    #[tokio::test]
    async fn job_lease_procedures_guard_and_drive_store() {
        use crate::core::user_manager::UserRole;
        use crate::job::JobStore;
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let operator = generate_token("operator", UserRole::Operator).unwrap();

        // Create a job through the write procedure to lease it.
        let create_url = format!("{base}/api/topcoat/jobs/create");
        let payload = "{\"kind\":\"inference\",\"priority\":1}";
        let create_args = format!("[{}]", serde_json::Value::String(payload.to_string()));
        let body = client
            .post(&create_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(create_args)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        let job_id: String = serde_json::from_str(&body).unwrap_or(body);

        let lease_url = format!("{base}/api/topcoat/jobs/lease");
        let lease_args = format!("[\"{job_id}\",\"tc9b-owner\"]");

        let response = client
            .post(&lease_url)
            .header("content-type", "application/json")
            .body(lease_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&lease_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(lease_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let response = client
            .post(&lease_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(lease_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");

        // Renew with the epoch the store holds after the acquire.
        let stored = JobStore::global().get(&job_id).unwrap().unwrap();
        let epoch = stored.lease_epoch.unwrap();
        let renew_url = format!("{base}/api/topcoat/jobs/lease/renew");
        let renew_args = format!("[\"{job_id}\",\"{epoch}\"]");
        let response = client
            .post(&renew_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(renew_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
    }

    /// Creates a job through the write procedure and returns its id.
    async fn create_job(base: &str, operator: &str) -> String {
        let client = reqwest::Client::new();
        let payload = "{\"kind\":\"inference\",\"priority\":1}";
        let args = format!("[{}]", serde_json::Value::String(payload.to_string()));
        let body = client
            .post(format!("{base}/api/topcoat/jobs/create"))
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        serde_json::from_str(&body).unwrap_or(body)
    }

    /// TC-9b: the patch procedure keeps the jobs guard and updates the status.
    #[tokio::test]
    async fn job_patch_guards_write_and_updates() {
        use crate::core::user_manager::UserRole;
        use crate::job::{JobStatus, JobStore};
        use crate::network::auth::generate_token;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let job_id = create_job(&base, &operator).await;

        let patch_url = format!("{base}/api/topcoat/jobs/patch");
        let patch_args = format!("[\"{job_id}\",\"scheduled\",\"\"]");

        let response = client
            .post(&patch_url)
            .header("content-type", "application/json")
            .body(patch_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&patch_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(patch_args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let response = client
            .post(&patch_url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(patch_args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = JobStore::global().get(&job_id).unwrap().unwrap();
        assert_eq!(stored.status, JobStatus::Scheduled);
    }

    /// TC-9b: raid artifact create keeps the API's auth-only bar and stores
    /// the decoded bytes in the attached manager.
    #[cfg(feature = "test-utils")]
    #[tokio::test]
    async fn raid_artifact_create_requires_auth_and_stores() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use crate::raid::{RaidConfig, RaidManager};
        use std::sync::Arc;

        let temp = tempfile::TempDir::new().unwrap();
        let mut config = RaidConfig::default_for_platform();
        config.base_path = temp.path().to_path_buf();
        let manager = Arc::new(RaidManager::new(config));
        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        state.attach_raid_manager_for_test(manager.clone()).unwrap();
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let args = "[\"tc9b-artifact\",\"aGVsbG8=\"]";
        let url = format!("{base}/api/topcoat/raid/artifact/create");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // The API route is auth-only: any valid role passes (documented gap,
        // UIX-8.1/8.2), so the procedure must not be stricter than the API.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let stored = manager.list_artifacts().await;
        assert!(stored
            .iter()
            .any(|artifact| artifact.name == "tc9b-artifact"));
    }

    /// TC-9b: instance create keeps the API's auth-only bar and stores the
    /// instance in the attached manager.
    #[cfg(feature = "test-utils")]
    #[tokio::test]
    async fn instance_create_requires_auth_and_stores() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use crate::runtime::instance::InstanceManager;
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let manager = Arc::new(tokio::sync::RwLock::new(InstanceManager::new()));
        state
            .attach_instance_manager_for_test(manager.clone())
            .unwrap();
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let payload = "{\"instance\":{\"model_id\":\"tc9b-model\"}}";
        let args = format!("[{}]", serde_json::Value::String(payload.to_string()));
        let url = format!("{base}/api/topcoat/instances/create");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // The API route is auth-only: any valid role passes (documented gap,
        // UIX-8.1/8.2), so the procedure must not be stricter than the API.
        let viewer = generate_token("viewer", UserRole::Viewer).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {viewer}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let listed = manager.read().await.list_instances().await;
        assert!(listed
            .iter()
            .any(|instance| instance.model_id == "tc9b-model"));
    }

    /// TC-9b: the VM delete procedure keeps the delete:all/write:vm guard.
    #[cfg(feature = "test-utils")]
    #[tokio::test]
    async fn vm_delete_guards_write_and_removes() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use crate::vm::{VmIsolation, VmResources};
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let manager = Arc::new(crate::vm::VmManager::new());
        state.attach_vm_manager_for_test(manager.clone()).unwrap();
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let resources = VmResources {
            cpu_cores: 1,
            memory_mb: 256,
            gpu_required: false,
            gpu_scheduling_policy: None,
        };
        let instance = manager
            .create_instance(
                "tc9b-del".to_string(),
                resources,
                VmIsolation::ProcessSandbox,
            )
            .await
            .unwrap();
        let id = instance.id.to_string();
        let args = format!("[\"{id}\"]");
        let url = format!("{base}/api/topcoat/vm/delete");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Operator holds no write:vm/delete:all -> 403.
        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let listed = manager.list_instances().await;
        assert!(!listed.iter().any(|instance| instance.id.to_string() == id));
    }

    /// TC-9b: the VM action procedure keeps the write guard and starts.
    #[cfg(feature = "test-utils")]
    #[tokio::test]
    async fn vm_action_guards_write_and_starts() {
        use crate::core::user_manager::UserRole;
        use crate::network::auth::generate_token;
        use crate::vm::{VmIsolation, VmResources, VmStatus};
        use std::sync::Arc;

        let state: ApiContext = Arc::new(crate::core::state::AppState::new());
        let manager = Arc::new(crate::vm::VmManager::new());
        state.attach_vm_manager_for_test(manager.clone()).unwrap();
        let base = serve(Some(state)).await;
        let client = reqwest::Client::new();
        let resources = VmResources {
            cpu_cores: 1,
            memory_mb: 256,
            gpu_required: false,
            gpu_scheduling_policy: None,
        };
        let instance = manager
            .create_instance(
                "tc9b-act".to_string(),
                resources,
                VmIsolation::ProcessSandbox,
            )
            .await
            .unwrap();
        let id = instance.id.to_string();
        let args = format!("[\"{id}\",\"start\"]");
        let url = format!("{base}/api/topcoat/vm/action");

        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNAUTHORIZED);

        let operator = generate_token("operator", UserRole::Operator).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {operator}"))
            .body(args.clone())
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FORBIDDEN);

        let admin = generate_token("admin", UserRole::Admin).unwrap();
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {admin}"))
            .body(args)
            .send()
            .await
            .unwrap();
        let code = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(code, reqwest::StatusCode::OK, "body: {body}");
        let listed = manager.list_instances().await;
        let found = listed
            .iter()
            .find(|instance| instance.id.to_string() == id)
            .unwrap();
        assert!(matches!(found.status, VmStatus::Running));
    }
}
