use axum::extract::{Query, State};

use crate::error::{AppError, ErrorResponse, RequestError};
use crate::modules::dev_logs::request::DevEmailLogQuery;
use crate::modules::dev_logs::response::DevEmailLogResponse;
use crate::modules::dev_logs::service::DevLogsService;
use crate::state::AppState;

/// Fetch the latest ephemeral 2FA verification email preview when `DEV_MODE=true`.
#[utoipa::path(
    get,
    path = "/dev/email-logs/latest",
    tag = "Dev",
    params(DevEmailLogQuery),
    responses(
        (status = 200, description = "Latest verification email preview", body = DevEmailLogResponse),
        (status = 404, description = "Dev mode disabled or no recent email found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn get_latest_email_log(
    State(state): State<AppState>,
    Query(query): Query<DevEmailLogQuery>,
) -> Result<DevEmailLogResponse, AppError> {
    if !state.config.dev_mode {
        return Err(RequestError::RouteNotFound.into());
    }

    let service = DevLogsService::new(state.redis);
    Ok(service.get_latest_email_log(query.email.as_deref()).await?)
}
