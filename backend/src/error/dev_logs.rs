use thiserror::Error;

use crate::error::redis::RedisError;

#[derive(Debug, Error)]
pub enum DevLogsError {
    #[error("No recent verification email found")]
    NotFound,
    #[error(transparent)]
    Redis(#[from] RedisError),
}
