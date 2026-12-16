//! TC-9a/TC-9b: Topcoat UI shell behind the optional `topcoat-ui` feature.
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
pub fn topcoat_router(app: axum::Router) -> Router {
    Router::builder()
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
        .route(TowerRoute::any("/{*rest}", app))
        .build()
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

#[page("/ui/memory")]
async fn memory(cx: &Cx) -> topcoat::Result<impl View + '_> {
    let _ = cx;
    Ok(page_doc(
        cx,
        "Memory",
        poll_script(&[("data", "/api/v1/memory/shards")]),
    ))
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Serves the shell on an ephemeral loopback port with a marker axum app.
    async fn serve() -> String {
        let app =
            axum::Router::new().route("/marker", axum::routing::get(|| async { "axum-marker" }));
        let router = topcoat_router(app);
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
        let base = serve().await;
        let client = reqwest::Client::new();
        for path in MIGRATED_PAGES {
            let r = client
                .get(format!("{base}{path}"))
                .send()
                .await
                .unwrap_or_else(|e| panic!("{path}: {e}"));
            assert_eq!(r.status(), reqwest::StatusCode::OK, "{path}");
            let body = r.text().await.unwrap();
            assert!(body.contains("id=\"data\""), "{path} lost its data div");
        }
        // Everything else still reaches the axum app through the catch-all.
        let r = client.get(format!("{base}/marker")).send().await.unwrap();
        assert_eq!(r.status(), reqwest::StatusCode::OK);
        assert_eq!(r.text().await.unwrap(), "axum-marker");
    }
}
