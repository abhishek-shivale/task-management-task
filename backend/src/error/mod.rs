pub mod auth;
pub mod config;
pub mod db;
pub mod dev_logs;
pub mod email;
pub mod redis;
pub mod request;
pub mod security;
pub mod seed;
pub mod task;

pub use auth::AuthError;
pub use config::ConfigError;
pub use db::DbError;
pub use dev_logs::DevLogsError;
pub use email::EmailError;
pub use redis::RedisError;
pub use request::RequestError;
pub use security::SecurityError;
pub use seed::SeedError;
pub use task::TaskError;

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use thiserror::Error;
use utoipa::ToSchema;

const INTERNAL_ERROR_MESSAGE: &str = "An internal server error occurred";

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
pub struct ErrorBody {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
pub struct ErrorResponse {
    pub error: ErrorBody,
}

impl ErrorResponse {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            error: ErrorBody {
                code: code.to_string(),
                message: message.into(),
            },
        }
    }
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error(transparent)]
    Seed(#[from] SeedError),
    #[error(transparent)]
    Auth(#[from] AuthError),
    #[error(transparent)]
    Task(#[from] TaskError),
    #[error(transparent)]
    DevLogs(#[from] DevLogsError),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Redis(#[from] RedisError),
    #[error(transparent)]
    Email(#[from] EmailError),
    #[error(transparent)]
    Security(#[from] SecurityError),
    #[error(transparent)]
    Config(#[from] ConfigError),
}

impl AppError {
    pub fn status_and_body(&self) -> (StatusCode, ErrorResponse) {
        match self {
            Self::Request(err) => map_request_error(err),
            Self::Seed(err) => map_seed_error(err),
            Self::Auth(err) => map_auth_error(err),
            Self::Task(err) => map_task_error(err),
            Self::DevLogs(err) => map_dev_logs_error(err),
            Self::Email(err) => map_email_error(err),
            Self::Db(_) | Self::Redis(_) | Self::Security(_) | Self::Config(_) => {
                internal_response()
            }
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, body) = self.status_and_body();

        if status.is_server_error() {
            tracing::error!(error = %self, status = status.as_u16(), "Internal server error");
        } else if matches!(
            status,
            StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY
        ) {
            tracing::warn!(error = %self, status = status.as_u16(), code = %body.error.code, "Client request rejected");
        }

        (status, Json(body)).into_response()
    }
}

fn internal_response() -> (StatusCode, ErrorResponse) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        ErrorResponse::new("INTERNAL_ERROR", INTERNAL_ERROR_MESSAGE),
    )
}

fn map_request_error(err: &RequestError) -> (StatusCode, ErrorResponse) {
    match err {
        RequestError::BodyRead(_) => (
            StatusCode::BAD_REQUEST,
            ErrorResponse::new("BAD_REQUEST", "Invalid request body"),
        ),
        RequestError::InvalidJson(_) => (
            StatusCode::BAD_REQUEST,
            ErrorResponse::new("BAD_REQUEST", "Invalid JSON request body"),
        ),
        RequestError::RouteNotFound => (
            StatusCode::NOT_FOUND,
            ErrorResponse::new("NOT_FOUND", "Route not found"),
        ),
        RequestError::MethodNotAllowed => (
            StatusCode::METHOD_NOT_ALLOWED,
            ErrorResponse::new(
                "METHOD_NOT_ALLOWED",
                "HTTP method not allowed for this route",
            ),
        ),
    }
}

fn map_seed_error(err: &SeedError) -> (StatusCode, ErrorResponse) {
    match err {
        SeedError::InvalidDefaultPassword => (
            StatusCode::UNPROCESSABLE_ENTITY,
            ErrorResponse::new(
                "VALIDATION_ERROR",
                "Password must be between 8 and 128 characters",
            ),
        ),
        SeedError::MissingUserAfterConflict { .. } | SeedError::Db(_) | SeedError::Security(_) => {
            internal_response()
        }
    }
}

fn map_auth_error(err: &AuthError) -> (StatusCode, ErrorResponse) {
    match err {
        AuthError::InvalidCredentials => (
            StatusCode::UNAUTHORIZED,
            ErrorResponse::new("UNAUTHORIZED", "Invalid email or password"),
        ),
        AuthError::ChallengeNotFound => (
            StatusCode::UNAUTHORIZED,
            ErrorResponse::new("UNAUTHORIZED", "Verification challenge not found"),
        ),
        AuthError::ChallengeExpired => (
            StatusCode::UNAUTHORIZED,
            ErrorResponse::new("UNAUTHORIZED", "Verification code has expired"),
        ),
        AuthError::ChallengeAlreadyUsed => (
            StatusCode::UNAUTHORIZED,
            ErrorResponse::new("UNAUTHORIZED", "Verification code has already been used"),
        ),
        AuthError::TooManyAttempts => (
            StatusCode::TOO_MANY_REQUESTS,
            ErrorResponse::new("TOO_MANY_ATTEMPTS", "Too many verification attempts"),
        ),
        AuthError::InvalidOtpCode => (
            StatusCode::UNAUTHORIZED,
            ErrorResponse::new("UNAUTHORIZED", "Invalid verification code"),
        ),
        AuthError::MissingAuthToken => (
            StatusCode::UNAUTHORIZED,
            ErrorResponse::new("UNAUTHORIZED", "Authentication token is required"),
        ),
        AuthError::InvalidAuthToken => (
            StatusCode::UNAUTHORIZED,
            ErrorResponse::new("UNAUTHORIZED", "Invalid or expired authentication token"),
        ),
        AuthError::Forbidden => (
            StatusCode::FORBIDDEN,
            ErrorResponse::new(
                "FORBIDDEN",
                "You do not have permission to perform this action",
            ),
        ),
        AuthError::Email(email_err) => map_email_error(email_err),
        AuthError::Db(_) | AuthError::Redis(_) | AuthError::Security(_) => internal_response(),
    }
}

fn map_task_error(err: &TaskError) -> (StatusCode, ErrorResponse) {
    match err {
        TaskError::NotFound => (
            StatusCode::NOT_FOUND,
            ErrorResponse::new("NOT_FOUND", "Task not found"),
        ),
        TaskError::InvalidTitle => (
            StatusCode::UNPROCESSABLE_ENTITY,
            ErrorResponse::new(
                "VALIDATION_ERROR",
                "Task title must be between 1 and 200 characters",
            ),
        ),
        TaskError::InvalidStatus => (
            StatusCode::UNPROCESSABLE_ENTITY,
            ErrorResponse::new("VALIDATION_ERROR", "Invalid task status"),
        ),
        TaskError::InvalidPriority => (
            StatusCode::UNPROCESSABLE_ENTITY,
            ErrorResponse::new("VALIDATION_ERROR", "Invalid task priority"),
        ),
        TaskError::EmptyTaskIds => (
            StatusCode::UNPROCESSABLE_ENTITY,
            ErrorResponse::new("VALIDATION_ERROR", "At least one task ID must be provided"),
        ),
        TaskError::EmptyAssignment => (
            StatusCode::UNPROCESSABLE_ENTITY,
            ErrorResponse::new("VALIDATION_ERROR", "Assignee must be provided"),
        ),
        TaskError::AssigneeNotFound => (
            StatusCode::NOT_FOUND,
            ErrorResponse::new("NOT_FOUND", "Assignee not found"),
        ),
        TaskError::Forbidden => (
            StatusCode::FORBIDDEN,
            ErrorResponse::new(
                "FORBIDDEN",
                "You do not have permission to access this task",
            ),
        ),
        TaskError::Db(_) | TaskError::Redis(_) => internal_response(),
    }
}

fn map_dev_logs_error(err: &DevLogsError) -> (StatusCode, ErrorResponse) {
    match err {
        DevLogsError::NotFound => (
            StatusCode::NOT_FOUND,
            ErrorResponse::new("NOT_FOUND", "No recent verification email found"),
        ),
        DevLogsError::Redis(_) => internal_response(),
    }
}

fn map_email_error(err: &EmailError) -> (StatusCode, ErrorResponse) {
    match err {
        EmailError::InvalidRecipientAddress { .. } => (
            StatusCode::BAD_REQUEST,
            ErrorResponse::new("BAD_REQUEST", "Invalid recipient email address"),
        ),
        EmailError::InvalidSenderAddress { .. }
        | EmailError::MessageBuild(_)
        | EmailError::SmtpDelivery(_) => internal_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_masked_internal(err: AppError, forbidden_substrings: &[&str]) {
        let (status, body) = err.status_and_body();
        let serialized = serde_json::to_string(&body).expect("serialize error response");

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body.error.code, "INTERNAL_ERROR");
        assert_eq!(body.error.message, INTERNAL_ERROR_MESSAGE);
        for secret in forbidden_substrings {
            assert!(
                !serialized.contains(secret),
                "response leaked internal detail '{secret}': {serialized}"
            );
        }
    }

    #[test]
    fn masks_db_error() {
        let sqlx_err = sqlx::Error::Protocol("SELECT * FROM secret_table failed".to_string());
        let db_err = DbError::from(sqlx_err);
        assert_masked_internal(
            AppError::from(db_err),
            &["SELECT", "secret_table", "Protocol"],
        );
    }

    #[test]
    fn masks_redis_error() {
        let parse_err = serde_json::from_str::<serde_json::Value>("{bad").unwrap_err();
        let redis_err = RedisError::Deserialize {
            key: "otp:secret-user-key".to_string(),
            source: parse_err,
        };
        assert_masked_internal(
            AppError::from(redis_err),
            &["otp:secret-user-key", "key must be a string"],
        );
    }

    #[test]
    fn maps_email_errors_and_masks_smtp_internals() {
        let (status, body) = AppError::from(EmailError::InvalidRecipientAddress {
            address: "not-an-email".to_string(),
        })
        .status_and_body();
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body.error.code, "BAD_REQUEST");

        assert_masked_internal(
            AppError::from(EmailError::SmtpDelivery(
                "AUTH LOGIN failed against smtp.internal:587".to_string(),
            )),
            &["AUTH LOGIN", "smtp.internal"],
        );
        assert_masked_internal(
            AppError::from(EmailError::MessageBuild("bad MIME boundary".to_string())),
            &["MIME"],
        );
        assert_masked_internal(
            AppError::from(EmailError::InvalidSenderAddress {
                address: "ops@secret.internal".to_string(),
                reason: "missing domain".to_string(),
            }),
            &["ops@secret.internal", "missing domain"],
        );
    }

    #[test]
    fn masks_security_and_config_errors() {
        assert_masked_internal(
            AppError::from(SecurityError::PasswordHash(
                "argon2 internal salt failure".to_string(),
            )),
            &["argon2", "salt"],
        );
        assert_masked_internal(
            AppError::from(SecurityError::InvalidStoredHash(
                "$argon2id$corrupt".to_string(),
            )),
            &["corrupt", "$argon2id$"],
        );
        assert_masked_internal(
            AppError::from(ConfigError::MissingVar("JWT_SECRET")),
            &["JWT_SECRET"],
        );
    }

    #[test]
    fn maps_request_errors() {
        let cases = [
            (
                RequestError::BodyRead("socket reset".into()),
                StatusCode::BAD_REQUEST,
                "BAD_REQUEST",
                "Invalid request body",
            ),
            (
                RequestError::InvalidJson("expected value at line 1 column 2".into()),
                StatusCode::BAD_REQUEST,
                "BAD_REQUEST",
                "Invalid JSON request body",
            ),
            (
                RequestError::RouteNotFound,
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
                "Route not found",
            ),
            (
                RequestError::MethodNotAllowed,
                StatusCode::METHOD_NOT_ALLOWED,
                "METHOD_NOT_ALLOWED",
                "HTTP method not allowed for this route",
            ),
        ];

        for (err, expected_status, expected_code, expected_msg) in cases {
            let (status, body) = AppError::from(err).status_and_body();
            assert_eq!(status, expected_status);
            assert_eq!(body.error.code, expected_code);
            assert_eq!(body.error.message, expected_msg);
        }
    }

    #[test]
    fn maps_seed_errors() {
        let (status, body) = AppError::from(SeedError::InvalidDefaultPassword).status_and_body();
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body.error.code, "VALIDATION_ERROR");
        assert_eq!(
            body.error.message,
            "Password must be between 8 and 128 characters"
        );

        assert_masked_internal(
            AppError::from(SeedError::MissingUserAfterConflict {
                email: "admin@example.com".to_string(),
            }),
            &["admin@example.com", "conflict"],
        );
    }

    #[test]
    fn maps_auth_errors() {
        let cases = [
            (
                AuthError::InvalidCredentials,
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED",
            ),
            (
                AuthError::ChallengeNotFound,
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED",
            ),
            (
                AuthError::ChallengeExpired,
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED",
            ),
            (
                AuthError::ChallengeAlreadyUsed,
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED",
            ),
            (
                AuthError::TooManyAttempts,
                StatusCode::TOO_MANY_REQUESTS,
                "TOO_MANY_ATTEMPTS",
            ),
            (
                AuthError::InvalidOtpCode,
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED",
            ),
            (
                AuthError::MissingAuthToken,
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED",
            ),
            (
                AuthError::InvalidAuthToken,
                StatusCode::UNAUTHORIZED,
                "UNAUTHORIZED",
            ),
            (AuthError::Forbidden, StatusCode::FORBIDDEN, "FORBIDDEN"),
        ];

        for (err, expected_status, expected_code) in cases {
            let (status, body) = AppError::from(err).status_and_body();
            assert_eq!(status, expected_status);
            assert_eq!(body.error.code, expected_code);
        }

        let db_err = DbError::from(sqlx::Error::Protocol("internal auth query".into()));
        assert_masked_internal(
            AppError::from(AuthError::from(db_err)),
            &["internal auth query"],
        );
    }

    #[test]
    fn maps_task_errors() {
        let cases = [
            (TaskError::NotFound, StatusCode::NOT_FOUND, "NOT_FOUND"),
            (
                TaskError::InvalidTitle,
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDATION_ERROR",
            ),
            (
                TaskError::InvalidStatus,
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDATION_ERROR",
            ),
            (
                TaskError::InvalidPriority,
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDATION_ERROR",
            ),
            (
                TaskError::EmptyTaskIds,
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDATION_ERROR",
            ),
            (
                TaskError::EmptyAssignment,
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDATION_ERROR",
            ),
            (
                TaskError::AssigneeNotFound,
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
            ),
            (TaskError::Forbidden, StatusCode::FORBIDDEN, "FORBIDDEN"),
        ];

        for (err, expected_status, expected_code) in cases {
            let (status, body) = AppError::from(err).status_and_body();
            assert_eq!(status, expected_status);
            assert_eq!(body.error.code, expected_code);
        }

        let db_err = DbError::from(sqlx::Error::Protocol("internal task query".into()));
        assert_masked_internal(
            AppError::from(TaskError::from(db_err)),
            &["internal task query"],
        );
    }

    #[test]
    fn maps_dev_logs_error() {
        let (status, body) = AppError::from(DevLogsError::NotFound).status_and_body();
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body.error.code, "NOT_FOUND");
        assert_eq!(body.error.message, "No recent verification email found");
    }
}
