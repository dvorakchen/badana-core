use axum::http::{HeaderValue, Method, header};
use axum::{
    Router, middleware,
    routing::{get, post},
};
use sqlx::PgPool;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::config::AppConfig;
use crate::handlers;

pub fn create_router(config: &AppConfig, pool: PgPool) -> Router {
    let state = (pool, config.jwt_secret.clone());

    let cors = CorsLayer::new()
        .allow_origin(config.allowed_origin.parse::<HeaderValue>().unwrap())
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::PATCH,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::ACCEPT])
        .allow_credentials(true);

    Router::new()
        .route("/api/auth/login", post(handlers::login))
        .route(
            "/api/me",
            get(handlers::me).route_layer(middleware::from_fn_with_state(
                state.clone(),
                crate::middleware::auth_middleware,
            )),
        )
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(cors)
}
