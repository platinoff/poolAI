//! TC-2/TC-3 pilot (feature `topcoat-pilot`): the read-only help page served
//! twice on loopback - by the existing axum UI router and by Topcoat - so the
//! two can be measured side by side. Nothing here is wired into the app and
//! the hub ports (`:9999` / `:8091`) are never touched.
//!
//! Run: `cargo run -j1 --features topcoat-pilot --bin topcoat-pilot`

use poolai::core::state::ApiContext;
use poolai::ui::create_ui_routes;
use std::future::Future;
use topcoat::{
    context::Cx,
    router::{module_router, page},
    view::{view, View},
};

const AXUM_ADDR: &str = "127.0.0.1:38181";
const TOPCOAT_PORT: &str = "38180";

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    // Comparator: the real /ui/help page from the existing axum UI router.
    let ui = create_ui_routes().with_state(ApiContext::default());
    let listener = tokio::net::TcpListener::bind(AXUM_ADDR).await?;
    tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, ui).await {
            eprintln!("axum comparator stopped: {e}");
        }
    });

    // Pilot: the same content rendered by Topcoat, loopback only.
    std::env::set_var("HOST", "127.0.0.1");
    std::env::set_var("PORT", TOPCOAT_PORT);
    println!("axum comparator: http://{AXUM_ADDR}/help");
    println!("topcoat pilot:    http://127.0.0.1:{TOPCOAT_PORT}/");
    topcoat::start(module_router!().build()).await?;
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
