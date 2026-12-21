pub mod handler;
pub mod repository;
pub mod request;
pub mod response;
pub mod service;

use axum::Router;
use axum::routing::{get, post};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/login", post(handler::login))
        .route("/auth/verify-2fa", post(handler::verify_2fa))
        .route("/auth/me", get(handler::me))
}
