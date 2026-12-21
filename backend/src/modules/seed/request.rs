use serde::Deserialize;
use utoipa::ToSchema;

use crate::error::SeedError;

pub const DEFAULT_SEED_PASSWORD: &str = "password123";
const MIN_PASSWORD_LEN: usize = 8;
const MAX_PASSWORD_LEN: usize = 128;

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct SeedUsersRequest {
    /// Optional default password applied to newly created seed users (8..=128 chars).
    /// Defaults to `"password123"` when omitted.
    #[schema(example = "password123", min_length = 8, max_length = 128)]
    pub default_password: Option<String>,
}

impl SeedUsersRequest {
    pub fn validate(&self) -> Result<(), SeedError> {
        if let Some(password) = &self.default_password {
            let trimmed = password.trim();
            if trimmed.is_empty()
                || trimmed.chars().count() < MIN_PASSWORD_LEN
                || password.chars().count() > MAX_PASSWORD_LEN
            {
                return Err(SeedError::InvalidDefaultPassword);
            }
        }
        Ok(())
    }

    pub fn resolved_password(&self) -> &str {
        self.default_password
            .as_deref()
            .unwrap_or(DEFAULT_SEED_PASSWORD)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_omitted_password() {
        let req = SeedUsersRequest {
            default_password: None,
        };
        assert!(req.validate().is_ok());
        assert_eq!(req.resolved_password(), DEFAULT_SEED_PASSWORD);
    }

    #[test]
    fn accepts_valid_password() {
        let req = SeedUsersRequest {
            default_password: Some("strongpass123".to_string()),
        };
        assert!(req.validate().is_ok());
        assert_eq!(req.resolved_password(), "strongpass123");
    }

    #[test]
    fn rejects_short_password() {
        let req = SeedUsersRequest {
            default_password: Some("short".to_string()),
        };
        let err = req.validate().expect_err("short password should fail");
        assert!(matches!(err, SeedError::InvalidDefaultPassword));
    }

    #[test]
    fn rejects_whitespace_only_password() {
        let req = SeedUsersRequest {
            default_password: Some("        ".to_string()),
        };
        let err = req
            .validate()
            .expect_err("whitespace-only password should fail");
        assert!(matches!(err, SeedError::InvalidDefaultPassword));
    }

    #[test]
    fn rejects_too_long_password() {
        let req = SeedUsersRequest {
            default_password: Some("a".repeat(129)),
        };
        let err = req.validate().expect_err("too long password should fail");
        assert!(matches!(err, SeedError::InvalidDefaultPassword));
    }
}
