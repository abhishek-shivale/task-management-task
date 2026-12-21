pub mod config;
pub mod db;
pub mod email;
pub mod error;
pub mod extractors;
pub mod logs;
pub mod middleware;
pub mod modules;
pub mod openapi;
pub mod redis;
pub mod security;
pub mod state;

use axum::Router;
use axum::http::{HeaderValue, Method, header};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::error::{AppError, RequestError};
use crate::state::AppState;

pub fn build_router(state: AppState) -> Router {
    let cors = build_cors_layer(&state.config.frontend_origin);

    Router::new()
        .merge(modules::seed::router())
        .merge(modules::auth::router())
        .merge(modules::dev_logs::router())
        .merge(modules::task::router())
        .with_state(state)
        .merge(openapi::swagger_router())
        .fallback(not_found_fallback)
        .method_not_allowed_fallback(method_not_allowed_fallback)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
}

async fn not_found_fallback() -> AppError {
    AppError::from(RequestError::RouteNotFound)
}

async fn method_not_allowed_fallback() -> AppError {
    AppError::from(RequestError::MethodNotAllowed)
}

fn build_cors_layer(frontend_origin: &str) -> CorsLayer {
    let base = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::ACCEPT]);

    match HeaderValue::from_str(frontend_origin) {
        Ok(origin) => base.allow_origin(origin),
        Err(err) => {
            tracing::warn!(
                origin = %frontend_origin,
                error = %err,
                "Invalid FRONTEND_ORIGIN header value; CORS allow_origin not set"
            );
            base
        }
    }
}
