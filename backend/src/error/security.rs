use thiserror::Error;

#[derive(Debug, Error)]
pub enum SecurityError {
    #[error("Failed to hash password: {0}")]
    PasswordHash(String),
    #[error("Stored password hash is malformed: {0}")]
    InvalidStoredHash(String),
    #[error("Failed to verify password hash: {0}")]
    PasswordVerify(String),
    #[error("Failed to initialize OTP HMAC: {0}")]
    OtpHmac(String),
    #[error("Failed to encode JWT: {0}")]
    JwtEncode(String),
    #[error("Security background task failed: {0}")]
    TaskJoin(#[from] tokio::task::JoinError),
}
