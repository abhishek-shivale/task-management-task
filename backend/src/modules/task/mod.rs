pub mod handler;
pub mod repository;
pub mod request;
pub mod response;
pub mod service;

use axum::Router;
use axum::routing::{get, patch, post};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/users", get(handler::list_users))
        .route(
            "/tasks",
            get(handler::list_tasks).post(handler::create_task),
        )
        .route("/tasks/assign", post(handler::assign_tasks))
        .route("/tasks/view-my-tasks", get(handler::view_my_tasks))
        .route("/tasks/{id}", patch(handler::update_task))
}
