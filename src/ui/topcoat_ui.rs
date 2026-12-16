//! TC-9a: Topcoat UI shell behind the optional `topcoat-ui` feature.
//!
//! Topcoat serves the migrated read-only pages and forwards everything else to
//! the existing axum app via `TowerRoute`, so `/api` and the not-yet-migrated
//! `/ui` pages keep working unchanged. Specific Topcoat routes win over the
//! catch-all (proven in the `topcoat-pilot` bin, 2026-12-15).

use std::future::Future;

use topcoat::{
    context::Cx,
    router::{page, tower::TowerRoute, Router},
    view::{view, View},
};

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
poll('data', '__URL__');
setInterval(() => poll('data', '__URL__'), 5000);
"#;

fn poll_script(url: &str) -> String {
    POLL_TEMPLATE.replace("__URL__", url)
}

/// Wraps the existing axum app: Topcoat owns the migrated pages, everything
/// else falls through to axum unchanged.
pub fn topcoat_router(app: axum::Router) -> Router {
    Router::builder()
        .page(status)
        .page(health)
        .page(metrics)
        .route(TowerRoute::any("/{*rest}", app))
        .build()
}

#[page("/ui/status")]
async fn status(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>"Status"</title></head>
            <body>
                <div id="data"></div>
                <script>(poll_script("/api/v1/status"))</script>
            </body>
        </html>
    })
}

#[page("/ui/health")]
async fn health(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>"Health"</title></head>
            <body>
                <div id="data"></div>
                <script>(poll_script("/api/v1/health"))</script>
            </body>
        </html>
    })
}

#[page("/ui/metrics")]
async fn metrics(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>"Metrics"</title></head>
            <body>
                <div id="data"></div>
                <script>(poll_script("/api/v1/metrics"))</script>
            </body>
        </html>
    })
}
