use thiserror::Error;

use crate::error::db::DbError;
use crate::error::email::EmailError;
use crate::error::redis::RedisError;
use crate::error::security::SecurityError;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Invalid email or password")]
    InvalidCredentials,
    #[error("Verification challenge not found")]
    ChallengeNotFound,
    #[error("Verification code has expired")]
    ChallengeExpired,
    #[error("Verification code has already been used")]
    ChallengeAlreadyUsed,
    #[error("Too many verification attempts")]
    TooManyAttempts,
    #[error("Invalid verification code")]
    InvalidOtpCode,
    #[error("Authentication token is required")]
    MissingAuthToken,
    #[error("Invalid or expired authentication token")]
    InvalidAuthToken,
    #[error("You do not have permission to perform this action")]
    Forbidden,
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Redis(#[from] RedisError),
    #[error(transparent)]
    Email(#[from] EmailError),
    #[error(transparent)]
    Security(#[from] SecurityError),
}
