use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct UserListItemResponse {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct UsersListResponse {
    pub users: Vec<UserListItemResponse>,
}

impl IntoResponse for UsersListResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TaskDetailResponse {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub status: String,
    pub priority: String,
    pub created_by_id: Uuid,
    pub assigned_to_id: Option<Uuid>,
    pub assigned_to: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl IntoResponse for TaskDetailResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

#[derive(Debug, Clone)]
pub struct CreatedTaskResponse(pub TaskDetailResponse);

impl IntoResponse for CreatedTaskResponse {
    fn into_response(self) -> Response {
        (StatusCode::CREATED, Json(self.0)).into_response()
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TasksListResponse {
    pub tasks: Vec<TaskDetailResponse>,
    pub total: usize,
}

impl IntoResponse for TasksListResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AssignTasksResponse {
    pub message: String,
    pub assigned_to: String,
    pub assigned_count: usize,
    pub task_ids: Vec<Uuid>,
}

impl IntoResponse for AssignTasksResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MyTaskItemResponse {
    pub id: Uuid,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub assigned_to: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MyTasksUserResponse {
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MyTasksSummaryResponse {
    pub total_assigned_tasks: usize,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CacheMetadataResponse {
    pub hit: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MyTasksResponse {
    pub user: MyTasksUserResponse,
    pub tasks: Vec<MyTaskItemResponse>,
    pub summary: MyTasksSummaryResponse,
    pub cache: CacheMetadataResponse,
}

impl IntoResponse for MyTasksResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}
