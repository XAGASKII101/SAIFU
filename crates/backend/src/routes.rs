use crate::state::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use saifu_shared::{ApiError, InstallCatalog};
use std::path::PathBuf;
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
};

pub fn build_router(state: AppState, dist_dir: PathBuf, assets_dir: PathBuf) -> Router {
    let index_file = dist_dir.join("index.html");
    let spa_service = ServeDir::new(&dist_dir).not_found_service(ServeFile::new(index_file));

    Router::new()
        .route("/api/health", get(health))
        .route("/api/install/releases", get(get_install_releases))
        .route("/api/install/platform/:platform", get(get_install_platform))
        .nest_service("/assets", ServeDir::new(assets_dir))
        .fallback_service(spa_service)
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "saifu-web"
    }))
}

async fn get_install_releases(State(state): State<AppState>) -> Json<InstallCatalog> {
    Json(state.get_install_catalog())
}

async fn get_install_platform(
    State(state): State<AppState>,
    Path(platform): Path<String>,
) -> Response {
    let catalog = state.get_install_catalog();
    match catalog.platforms.into_iter().find(|p| p.id == platform) {
        Some(entry) => (StatusCode::OK, Json(entry)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(ApiError {
                error: format!("Unsupported mobile platform: {platform}"),
            }),
        )
            .into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::http::Request;
    use tower::ServiceExt;

    fn test_router() -> Router {
        build_router(
            AppState::new(),
            PathBuf::from("dist"),
            PathBuf::from("assets"),
        )
    }

    #[tokio::test]
    async fn test_health_and_mobile_install_catalog() {
        let app = test_router();
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let cat_res = app
            .oneshot(
                Request::builder()
                    .uri("/api/install/releases")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(cat_res.status(), StatusCode::OK);
        let bytes = to_bytes(cat_res.into_body(), usize::MAX).await.unwrap();
        let catalog: InstallCatalog = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(catalog.platforms.len(), 2);
        assert_eq!(catalog.platforms[0].id, "ios");
        assert_eq!(catalog.platforms[1].id, "android");
    }
}
