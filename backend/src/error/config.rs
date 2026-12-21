use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Missing required environment variable: {0}")]
    MissingVar(&'static str),
    #[error("Invalid value for environment variable {name}: {reason}")]
    InvalidVar { name: &'static str, reason: String },
}
