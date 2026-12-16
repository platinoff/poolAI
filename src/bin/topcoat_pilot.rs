//! TC-2/TC-3/TC-7 pilot (feature `topcoat-pilot`): Topcoat serves the help page
//! and mounts the existing axum UI router via `TowerRoute` on one loopback
//! listener (Topcoat outer, axum inner). Nothing here is wired into the app and
//! the hub ports (`:9999` / `:8091`) are never touched.
//!
//! Run: `cargo run -j1 --features topcoat-pilot --bin topcoat-pilot`

use poolai::core::state::ApiContext;
use poolai::ui::create_ui_routes;
use std::future::Future;
use topcoat::{
    context::Cx,
    router::{module_router, page, tower::TowerRoute, StripPrefixLayer},
    view::{view, View},
};

const TOPCOAT_PORT: &str = "38180";

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    // TC-7: the existing axum UI app is mounted INSIDE the Topcoat router
    // (Topcoat outer, axum inner) on one loopback listener.
    let legacy = create_ui_routes().with_state(ApiContext::default());
    let router = module_router!()
        .route(TowerRoute::any("/legacy/{*rest}", legacy))
        .layer(StripPrefixLayer::new("/legacy"))
        .build();

    std::env::set_var("HOST", "127.0.0.1");
    std::env::set_var("PORT", TOPCOAT_PORT);
    println!("topcoat pilot:    http://127.0.0.1:{TOPCOAT_PORT}/");
    println!("axum UI mounted:  http://127.0.0.1:{TOPCOAT_PORT}/legacy/help");
    topcoat::start(router).await?;
    Ok(())
}

#[page]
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
                        <li><a href="/ui/status">"Check status"</a>" - is the server up? "<code>"GET /api/v1/status"</code></li>
                        <li><a href="/ui/workers">"Connect a worker"</a>" - register or inspect workers "<code>"GET /api/v1/workers"</code></li>
                        <li><a href="/ui/libs">"Register libraries"</a>" - models and weights "<code>"GET /api/v1/libraries"</code></li>
                    </ol>
                    <p class="muted">"Write operations require authentication with an appropriate role."</p>
                </div>
            </body>
        </html>
    })
}
