use thiserror::Error;

#[derive(Debug, Error)]
pub enum RedisError {
    #[error("Redis connection failed: {0}")]
    Connect(redis::RedisError),
    #[error("Redis command failed: {0}")]
    Command(redis::RedisError),
    #[error("Failed to serialize value for Redis key '{key}': {source}")]
    Serialize {
        key: String,
        source: serde_json::Error,
    },
    #[error("Failed to deserialize value for Redis key '{key}': {source}")]
    Deserialize {
        key: String,
        source: serde_json::Error,
    },
}
