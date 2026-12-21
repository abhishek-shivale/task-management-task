use axum::extract::{Path, State};
use uuid::Uuid;

use crate::error::{AppError, ErrorResponse};
use crate::extractors::SafeJson;
use crate::middleware::auth::{AdminUser, AuthUser};
use crate::modules::task::repository::TaskRepository;
use crate::modules::task::request::{AssignTasksRequest, CreateTaskRequest, UpdateTaskRequest};
use crate::modules::task::response::{
    AssignTasksResponse, CreatedTaskResponse, MyTasksResponse, TaskDetailResponse,
    TasksListResponse, UsersListResponse,
};
use crate::modules::task::service::TaskService;
use crate::state::AppState;

/// List all users (Admin only).
#[utoipa::path(
    get,
    path = "/users",
    tag = "Users",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "List of users", body = UsersListResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden (Admin only)", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn list_users(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> Result<UsersListResponse, AppError> {
    let service = TaskService::new(TaskRepository::new(state.db), state.redis);
    Ok(service.list_users().await?)
}

/// List all tasks (Admin only).
#[utoipa::path(
    get,
    path = "/tasks",
    tag = "Tasks",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "List of all tasks", body = TasksListResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden (Admin only)", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn list_tasks(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> Result<TasksListResponse, AppError> {
    let service = TaskService::new(TaskRepository::new(state.db), state.redis);
    Ok(service.list_tasks().await?)
}

/// Create a new task (Admin only).
#[utoipa::path(
    post,
    path = "/tasks",
    tag = "Tasks",
    security(("bearer_auth" = [])),
    request_body = CreateTaskRequest,
    responses(
        (status = 201, description = "Task created", body = TaskDetailResponse),
        (status = 400, description = "Malformed JSON request body", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden (Admin only)", body = ErrorResponse),
        (status = 404, description = "Assignee not found", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn create_task(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    SafeJson(request): SafeJson<CreateTaskRequest>,
) -> Result<CreatedTaskResponse, AppError> {
    let service = TaskService::new(TaskRepository::new(state.db), state.redis);
    Ok(service.create_task(admin.id, request).await?)
}

/// Assign one or more tasks to a user by email or ID (Admin only).
#[utoipa::path(
    post,
    path = "/tasks/assign",
    tag = "Tasks",
    security(("bearer_auth" = [])),
    request_body = AssignTasksRequest,
    responses(
        (status = 200, description = "Tasks assigned", body = AssignTasksResponse),
        (status = 400, description = "Malformed JSON request body", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden (Admin only)", body = ErrorResponse),
        (status = 404, description = "Task or assignee not found", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn assign_tasks(
    State(state): State<AppState>,
    _admin: AdminUser,
    SafeJson(request): SafeJson<AssignTasksRequest>,
) -> Result<AssignTasksResponse, AppError> {
    let service = TaskService::new(TaskRepository::new(state.db), state.redis);
    Ok(service.assign_tasks(request).await?)
}

/// Update a task and drop affected assignees' Redis caches (Admin only).
#[utoipa::path(
    patch,
    path = "/tasks/{id}",
    tag = "Tasks",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Task ID")),
    request_body = UpdateTaskRequest,
    responses(
        (status = 200, description = "Task updated", body = TaskDetailResponse),
        (status = 400, description = "Malformed JSON request body", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden (Admin only)", body = ErrorResponse),
        (status = 404, description = "Task or assignee not found", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn update_task(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(id): Path<Uuid>,
    SafeJson(request): SafeJson<UpdateTaskRequest>,
) -> Result<TaskDetailResponse, AppError> {
    let service = TaskService::new(TaskRepository::new(state.db), state.redis);
    Ok(service.update_task(id, request).await?)
}

/// View tasks assigned to the authenticated user (Redis cache-aside, drop-on-update).
#[utoipa::path(
    get,
    path = "/tasks/view-my-tasks",
    tag = "Tasks",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Assigned tasks for current user", body = MyTasksResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn view_my_tasks(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> Result<MyTasksResponse, AppError> {
    let service = TaskService::new(TaskRepository::new(state.db), state.redis);
    Ok(service
        .view_my_tasks(auth_user.id, auth_user.email, auth_user.role)
        .await?)
}
