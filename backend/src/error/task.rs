use thiserror::Error;

use crate::error::db::DbError;
use crate::error::redis::RedisError;

#[derive(Debug, Error)]
pub enum TaskError {
    #[error("Task not found")]
    NotFound,
    #[error("Task title must be between 1 and 200 characters")]
    InvalidTitle,
    #[error("Invalid task status")]
    InvalidStatus,
    #[error("Invalid task priority")]
    InvalidPriority,
    #[error("At least one task ID must be provided")]
    EmptyTaskIds,
    #[error("Assignee must be provided")]
    EmptyAssignment,
    #[error("Assignee not found")]
    AssigneeNotFound,
    #[error("You do not have permission to access this task")]
    Forbidden,
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Redis(#[from] RedisError),
}
