use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LoginResponse {
    pub login_challenge_id: Uuid,
    pub expires_in_seconds: u64,
    pub message: String,
}

impl IntoResponse for LoginResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AuthUserResponse {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub role: String,
}

impl IntoResponse for AuthUserResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Verify2faResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in_seconds: u64,
    pub user: AuthUserResponse,
}

impl IntoResponse for Verify2faResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}
