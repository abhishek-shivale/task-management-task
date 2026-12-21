use axum::extract::State;

use crate::error::{AppError, ErrorResponse};
use crate::extractors::OptionalJson;
use crate::modules::seed::repository::SeedRepository;
use crate::modules::seed::request::SeedUsersRequest;
use crate::modules::seed::response::SeedUsersResponse;
use crate::modules::seed::service::SeedService;
use crate::state::AppState;

/// Idempotently seed the default Admin and Staff users.
#[utoipa::path(
    post,
    path = "/seed/users",
    tag = "Seed",
    request_body(
        content = Option<SeedUsersRequest>,
        description = "Optional default password for newly created users (defaults to \"password123\").",
        content_type = "application/json"
    ),
    responses(
        (status = 201, description = "Seed users ensured successfully", body = SeedUsersResponse),
        (status = 400, description = "Malformed JSON request body", body = ErrorResponse),
        (status = 422, description = "Invalid default password", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn seed_users(
    State(state): State<AppState>,
    OptionalJson(request): OptionalJson<SeedUsersRequest>,
) -> Result<SeedUsersResponse, AppError> {
    let service = SeedService::new(SeedRepository::new(state.db));
    Ok(service.seed_users(request).await?)
}
