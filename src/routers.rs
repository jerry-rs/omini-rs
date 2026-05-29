use crate::state::AppState;
use axum::Router;
use axum::routing::{get, post};
use crate::handlers::auth::login::login_handler;
use crate::handlers::auth::me::me_handler;
use crate::handlers::auth::register::register_handler;

fn build_protected_routers() -> Router<AppState> {
    Router::new()
        .route("/api/v1/auth/logout",post(|| async { "/api/v1/auth/logout" }))
        .route("/api/v1/auth/me",get(me_handler))
}

fn build_public_routers() -> Router<AppState> {
    Router::new()
        .route("/api/health", get(|| async { "true" }))
        .route("/api/v1/auth/login", post(login_handler))
        .route("/api/v1/auth/register", post(register_handler))
}

pub(crate) fn build_global_routers(state: AppState) -> Router {
    Router::new()
        .merge(build_protected_routers())
        .merge(build_public_routers())
        .layer(tower_http::cors::CorsLayer::permissive())
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .layer(
            tower_http::decompression::DecompressionLayer::new()
                .zstd(true)
                .br(true)
                .gzip(true)
                .deflate(true),
        )
        .layer(
            tower_http::compression::CompressionLayer::new()
                .zstd(true)
                .br(true)
                .gzip(true)
                .deflate(true),
        )
        .with_state(state)
}
