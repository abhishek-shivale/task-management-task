use thiserror::Error;

#[derive(Debug, Error)]
pub enum RequestError {
    #[error("Failed to read request body: {0}")]
    BodyRead(String),
    #[error("Failed to parse JSON request body: {0}")]
    InvalidJson(String),
    #[error("Route not found")]
    RouteNotFound,
    #[error("HTTP method not allowed")]
    MethodNotAllowed,
}
