use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SeededUserResponse {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub role: String,
    pub created: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SeedUsersResponse {
    pub message: String,
    pub users: Vec<SeededUserResponse>,
}

impl IntoResponse for SeedUsersResponse {
    fn into_response(self) -> Response {
        (StatusCode::CREATED, Json(self)).into_response()
    }
}
