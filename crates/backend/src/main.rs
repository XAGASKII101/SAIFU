mod models;
mod routes;
mod state;

use state::AppState;
use std::net::SocketAddr;
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    let state = AppState::new();

    let dist_dir = std::env::var("SAIFU_DIST_DIR")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            let candidate = PathBuf::from("web/dist");
            if candidate.exists() {
                Some(candidate)
            } else {
                let fallback = PathBuf::from("crates/frontend/dist");
                fallback.exists().then_some(fallback)
            }
        });

    let assets_dir = std::env::var("SAIFU_ASSETS_DIR")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            let candidate = PathBuf::from("assets");
            candidate.exists().then_some(candidate)
        });

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8080);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    let app = routes::build_router(state, dist_dir, assets_dir);

    println!("SAIFU backend listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");
    axum::serve(listener, app)
        .await
        .expect("server terminated unexpectedly");
}
