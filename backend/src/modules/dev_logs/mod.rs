pub mod handler;
pub mod request;
pub mod response;
pub mod service;

use axum::Router;
use axum::routing::get;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/dev/email-logs/latest", get(handler::get_latest_email_log))
}
