use axum::Router;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};
use utoipa_swagger_ui::SwaggerUi;

use crate::error::{ErrorBody, ErrorResponse};
use crate::modules::auth::request::{LoginRequest, Verify2faRequest};
use crate::modules::auth::response::{AuthUserResponse, LoginResponse, Verify2faResponse};
use crate::modules::dev_logs::response::DevEmailLogResponse;
use crate::modules::seed::request::SeedUsersRequest;
use crate::modules::seed::response::{SeedUsersResponse, SeededUserResponse};
use crate::modules::task::request::{AssignTasksRequest, CreateTaskRequest, UpdateTaskRequest};
use crate::modules::task::response::{
    AssignTasksResponse, CacheMetadataResponse, MyTaskItemResponse, MyTasksResponse,
    MyTasksSummaryResponse, MyTasksUserResponse, TaskDetailResponse, TasksListResponse,
    UserListItemResponse, UsersListResponse,
};

struct BearerSecurityAddon;

impl Modify for BearerSecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .description(Some("JWT access token obtained from POST /auth/verify-2fa"))
                    .build(),
            ),
        );
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Task Management API",
        version = "0.1.0",
        description = "Task Management API with 2FA authentication, RBAC, Mailpit SMTP, and Redis cache-aside."
    ),
    modifiers(&BearerSecurityAddon),
    paths(
        crate::modules::seed::handler::seed_users,
        crate::modules::auth::handler::login,
        crate::modules::auth::handler::verify_2fa,
        crate::modules::auth::handler::me,
        crate::modules::dev_logs::handler::get_latest_email_log,
        crate::modules::task::handler::list_users,
        crate::modules::task::handler::list_tasks,
        crate::modules::task::handler::create_task,
        crate::modules::task::handler::assign_tasks,
        crate::modules::task::handler::update_task,
        crate::modules::task::handler::view_my_tasks
    ),
    components(schemas(
        SeedUsersRequest,
        SeedUsersResponse,
        SeededUserResponse,
        LoginRequest,
        LoginResponse,
        Verify2faRequest,
        Verify2faResponse,
        AuthUserResponse,
        DevEmailLogResponse,
        UserListItemResponse,
        UsersListResponse,
        CreateTaskRequest,
        AssignTasksRequest,
        AssignTasksResponse,
        UpdateTaskRequest,
        TaskDetailResponse,
        TasksListResponse,
        MyTaskItemResponse,
        MyTasksUserResponse,
        MyTasksSummaryResponse,
        CacheMetadataResponse,
        MyTasksResponse,
        ErrorResponse,
        ErrorBody
    )),
    tags(
        (name = "Seed", description = "Database seeding utilities"),
        (name = "Auth", description = "Password + email 2FA authentication"),
        (name = "Dev", description = "Development-only helpers (DEV_MODE=true)"),
        (name = "Users", description = "User directory (Admin only)"),
        (name = "Tasks", description = "Task management & Redis-cached staff view")
    )
)]
pub struct ApiDoc;

pub fn swagger_router() -> Router {
    Router::new().merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
}
