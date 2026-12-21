use thiserror::Error;

use crate::error::db::DbError;
use crate::error::security::SecurityError;

#[derive(Debug, Error)]
pub enum SeedError {
    #[error("Password must be between 8 and 128 characters")]
    InvalidDefaultPassword,
    #[error("Seed user '{email}' missing after conflict")]
    MissingUserAfterConflict { email: String },
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Security(#[from] SecurityError),
}
