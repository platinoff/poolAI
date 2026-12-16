//! TC-2/TC-3/TC-7/TC-8 pilot (feature `topcoat-pilot`): Topcoat serves the
//! read-only UI batch 1 and mounts the existing axum app via `TowerRoute` on
//! ONE loopback listener (Topcoat outer, axum inner):
//! - `/`, `/status`, `/health`, `/metrics` - Topcoat `view!` pages;
//! - `/api/*`    - the existing axum API router;
//! - `/legacy/*` - the existing axum UI router (fallback until the batch is default).
//!
//! Nothing here is wired into the app and the hub ports (`:9999` / `:8091`)
//! are never touched.
//!
//! Run: `cargo run -j1 --features topcoat-pilot --bin topcoat-pilot`

use axum::Router as AxumRouter;
use poolai::core::state::ApiContext;
use poolai::network::api::create_api_routes;
use poolai::ui::create_ui_routes;
use std::future::Future;
use topcoat::{
    context::Cx,
    router::{page, tower::TowerRoute, Router, StripPrefixLayer},
    view::{view, View},
};

const TOPCOAT_PORT: &str = "38180";

const POLL_STATUS: &str = r#"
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
poll('data', '/api/v1/status');
setInterval(() => poll('data', '/api/v1/status'), 5000);
"#;

const POLL_HEALTH: &str = r#"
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
poll('data', '/api/v1/health');
setInterval(() => poll('data', '/api/v1/health'), 5000);
"#;

const POLL_METRICS: &str = r#"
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
poll('data', '/api/v1/metrics');
setInterval(() => poll('data', '/api/v1/metrics'), 5000);
"#;

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let state = ApiContext::default();

    // Existing axum API, mounted at /api inside Topcoat.
    let api = AxumRouter::new()
        .nest("/api/v1", create_api_routes())
        .with_state(state.clone());

    // Existing axum UI, mounted at /legacy inside Topcoat (fallback).
    let legacy = create_ui_routes().with_state(state);

    let router = Router::builder()
        .page(home)
        .page(status)
        .page(health)
        .page(metrics)
        .page(probe)
        .route(TowerRoute::any("/api/{*rest}", api))
        .route(TowerRoute::any("/legacy/{*rest}", legacy))
        .layer(StripPrefixLayer::new("/legacy"))
        .build();

    std::env::set_var("HOST", "127.0.0.1");
    std::env::set_var("PORT", TOPCOAT_PORT);
    println!("topcoat pilot:      http://127.0.0.1:{TOPCOAT_PORT}/");
    println!("axum API mounted:   http://127.0.0.1:{TOPCOAT_PORT}/api/v1/status");
    println!("axum UI mounted:    http://127.0.0.1:{TOPCOAT_PORT}/legacy/help");
    topcoat::start(router).await?;
    Ok(())
}

#[page("/")]
async fn home(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>"Help"</title></head>
            <body>
                <div class="card">
                    <h2 style="margin-top:0">"Getting started"</h2>
                    <p class="muted">"PoolAI is a local-first grid/router. Start read-only, then connect workers."</p>
                    <h3>"First run in 3 steps"</h3>
                    <ol class="first-run">
                        <li><a href="/status">"Check status"</a>" - is the server up? "<code>"GET /api/v1/status"</code></li>
                        <li><a href="/legacy/workers">"Connect a worker"</a>" - register or inspect workers "<code>"GET /api/v1/workers"</code></li>
                        <li><a href="/legacy/libs">"Register libraries"</a>" - models and weights "<code>"GET /api/v1/libraries"</code></li>
                    </ol>
                    <p class="muted">"Write operations require authentication with an appropriate role."</p>
                </div>
            </body>
        </html>
    })
}

#[page("/status")]
async fn status(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>"Status"</title></head>
            <body>
                <div id="data"></div>
                <script>(POLL_STATUS)</script>
            </body>
        </html>
    })
}

#[page("/health")]
async fn health(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>"Health"</title></head>
            <body>
                <div id="data"></div>
                <script>(POLL_HEALTH)</script>
            </body>
        </html>
    })
}

#[page("/metrics")]
async fn metrics(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>"Metrics"</title></head>
            <body>
                <div id="data"></div>
                <script>(POLL_METRICS)</script>
            </body>
        </html>
    })
}

#[page("/legacy/probe")]
async fn probe(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! { <p>"topcoat-probe-wins"</p> })
}
