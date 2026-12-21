pub mod handler;
pub mod repository;
pub mod request;
pub mod response;
pub mod service;

use axum::Router;
use axum::routing::post;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/seed/users", post(handler::seed_users))
}
