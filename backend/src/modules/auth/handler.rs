use axum::extract::State;

use crate::error::{AppError, ErrorResponse};
use crate::extractors::SafeJson;
use crate::middleware::auth::AuthUser;
use crate::modules::auth::repository::AuthRepository;
use crate::modules::auth::request::{LoginRequest, Verify2faRequest};
use crate::modules::auth::response::{AuthUserResponse, LoginResponse, Verify2faResponse};
use crate::modules::auth::service::AuthService;
use crate::state::AppState;

/// Step 1 of authentication: validate credentials and send a 6-digit 2FA OTP email.
#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "2FA verification code sent to email", body = LoginResponse),
        (status = 400, description = "Malformed JSON request body", body = ErrorResponse),
        (status = 401, description = "Invalid email or password", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn login(
    State(state): State<AppState>,
    SafeJson(request): SafeJson<LoginRequest>,
) -> Result<LoginResponse, AppError> {
    let service = AuthService::new(
        AuthRepository::new(state.db),
        state.redis,
        state.email,
        state.config,
    );
    Ok(service.login(request).await?)
}

/// Step 2 of authentication: verify the 6-digit 2FA code and issue a JWT access token.
#[utoipa::path(
    post,
    path = "/auth/verify-2fa",
    tag = "Auth",
    request_body = Verify2faRequest,
    responses(
        (status = 200, description = "2FA verified and JWT issued", body = Verify2faResponse),
        (status = 400, description = "Malformed JSON request body", body = ErrorResponse),
        (status = 401, description = "Invalid, expired, missing, or already used challenge/code", body = ErrorResponse),
        (status = 429, description = "Too many verification attempts", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn verify_2fa(
    State(state): State<AppState>,
    SafeJson(request): SafeJson<Verify2faRequest>,
) -> Result<Verify2faResponse, AppError> {
    let service = AuthService::new(
        AuthRepository::new(state.db),
        state.redis,
        state.email,
        state.config,
    );
    Ok(service.verify_2fa(request).await?)
}

/// Return the currently authenticated user's profile.
#[utoipa::path(
    get,
    path = "/auth/me",
    tag = "Auth",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Authenticated user profile", body = AuthUserResponse),
        (status = 401, description = "Missing or invalid bearer token", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn me(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> Result<AuthUserResponse, AppError> {
    let service = AuthService::new(
        AuthRepository::new(state.db),
        state.redis,
        state.email,
        state.config,
    );
    Ok(service.me(auth_user.id).await?)
}
