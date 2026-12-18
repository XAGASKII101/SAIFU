use crate::models::{
    ApiError, AuthRequest, DepositRequest, InstallCatalog, RegisterRequest, SwapRequest,
    TransferRequest, WalletOverview, WithdrawRequest,
};
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use std::path::PathBuf;
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
};

pub fn build_router(state: AppState, dist_dir: Option<PathBuf>, assets_dir: Option<PathBuf>) -> Router {
    let mut router = Router::new()
        .route("/api/health", get(health))
        .route("/api/install/releases", get(get_install_releases))
        .route("/api/install/platform/:platform", get(get_install_platform))
        .route("/api/auth/register", post(post_register))
        .route("/api/auth/login", post(post_login))
        .route("/api/auth/passkey", post(post_passkey))
        .route("/api/wallet/overview", get(get_wallet_overview))
        .route("/api/wallet/deposit", post(post_deposit))
        .route("/api/wallet/swap", post(post_swap))
        .route("/api/wallet/withdraw", post(post_withdraw))
        .route("/api/wallet/transfer", post(post_transfer));

    if let Some(assets) = assets_dir.filter(|p| p.exists()) {
        router = router.nest_service("/assets", ServeDir::new(assets));
    }

    if let Some(dist) = dist_dir.filter(|p| p.exists()) {
        let index_file = dist.join("index.html");
        let spa_service = ServeDir::new(&dist).not_found_service(ServeFile::new(index_file));
        router = router.fallback_service(spa_service);
    }

    router.layer(CorsLayer::permissive()).with_state(state)
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "saifu-backend"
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

async fn post_register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Response {
    match state.register(payload).await {
        Ok(session) => (StatusCode::OK, Json(session)).into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, Json(ApiError { error: msg })).into_response(),
    }
}

async fn post_login(State(state): State<AppState>, Json(payload): Json<AuthRequest>) -> Response {
    match state.login(payload).await {
        Ok(session) => (StatusCode::OK, Json(session)).into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, Json(ApiError { error: msg })).into_response(),
    }
}

async fn post_passkey(State(state): State<AppState>) -> Response {
    let session = state.passkey_login().await;
    (StatusCode::OK, Json(session)).into_response()
}

async fn get_wallet_overview(State(state): State<AppState>) -> Json<WalletOverview> {
    Json(state.get_overview().await)
}

async fn post_deposit(
    State(state): State<AppState>,
    Json(payload): Json<DepositRequest>,
) -> Response {
    match state.deposit(payload).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, Json(ApiError { error: msg })).into_response(),
    }
}

async fn post_swap(State(state): State<AppState>, Json(payload): Json<SwapRequest>) -> Response {
    match state.swap(payload).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, Json(ApiError { error: msg })).into_response(),
    }
}

async fn post_withdraw(
    State(state): State<AppState>,
    Json(payload): Json<WithdrawRequest>,
) -> Response {
    match state.withdraw(payload).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, Json(ApiError { error: msg })).into_response(),
    }
}

async fn post_transfer(
    State(state): State<AppState>,
    Json(payload): Json<TransferRequest>,
) -> Response {
    match state.transfer(payload).await {
        Ok(overview) => (StatusCode::OK, Json(overview)).into_response(),
        Err(msg) => (StatusCode::BAD_REQUEST, Json(ApiError { error: msg })).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{AuthSession, WalletBucket};
    use axum::body::{to_bytes, Body};
    use axum::http::Request;
    use tower::ServiceExt;

    fn test_router() -> Router {
        build_router(AppState::new(), None, None)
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
    }

    #[tokio::test]
    async fn test_auth_and_wallet_dashboard_flow() {
        let state = AppState::new();
        let app = build_router(state.clone(), None, None);

        let reg_body = serde_json::to_string(&RegisterRequest {
            full_name: "Alex Dubem".to_string(),
            identifier: "alex@saifu.app".to_string(),
            password: "strongpassword123".to_string(),
        })
        .unwrap();

        let reg_res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth/register")
                    .header("content-type", "application/json")
                    .body(Body::from(reg_body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(reg_res.status(), StatusCode::OK);
        let bytes = to_bytes(reg_res.into_body(), usize::MAX).await.unwrap();
        let session: AuthSession = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(session.display_name, "Alex Dubem");

        let dep = state
            .deposit(DepositRequest {
                symbol: "USDC".to_string(),
                network: "Arbitrum One".to_string(),
                amount: 1000.0,
            })
            .await
            .unwrap();
        assert!((dep.overview.total_usd - 1000.0).abs() < 1e-6);

        let swp = state
            .swap(SwapRequest {
                from_symbol: "USDC".to_string(),
                to_symbol: "BTC".to_string(),
                amount: 900.0,
            })
            .await
            .unwrap();
        assert!((swp.received_amount - 0.01).abs() < 1e-6);

        let trf = state
            .transfer(TransferRequest {
                symbol: "USDC".to_string(),
                from_bucket: WalletBucket::Spot,
                to_bucket: WalletBucket::Funding,
                amount: 50.0,
            })
            .await
            .unwrap();
        let funding_usdc = trf
            .holdings
            .iter()
            .find(|h| h.symbol == "USDC" && h.bucket == WalletBucket::Funding)
            .unwrap()
            .balance;
        assert!((funding_usdc - 50.0).abs() < 1e-6);
    }
}
