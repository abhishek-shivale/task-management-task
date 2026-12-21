use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::AuthError;

#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    #[schema(example = "admin@example.com")]
    pub email: String,
    #[schema(example = "password123")]
    pub password: String,
}

impl LoginRequest {
    pub fn validate(&self) -> Result<String, AuthError> {
        let email = self.email.trim().to_ascii_lowercase();
        if email.is_empty() || !email.contains('@') || self.password.is_empty() {
            return Err(AuthError::InvalidCredentials);
        }
        Ok(email)
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct Verify2faRequest {
    pub login_challenge_id: Uuid,
    #[schema(example = "482910", min_length = 6, max_length = 6)]
    pub code: String,
}

impl Verify2faRequest {
    pub fn validate(&self) -> Result<&str, AuthError> {
        let code = self.code.trim();
        if code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
            return Err(AuthError::InvalidOtpCode);
        }
        Ok(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_request_normalizes_email() {
        let req = LoginRequest {
            email: "  Admin@Example.COM  ".to_string(),
            password: "password123".to_string(),
        };
        assert_eq!(req.validate().unwrap(), "admin@example.com");
    }

    #[test]
    fn login_request_rejects_empty_fields() {
        let empty_email = LoginRequest {
            email: "   ".to_string(),
            password: "password123".to_string(),
        };
        assert!(matches!(
            empty_email.validate(),
            Err(AuthError::InvalidCredentials)
        ));

        let empty_password = LoginRequest {
            email: "admin@example.com".to_string(),
            password: String::new(),
        };
        assert!(matches!(
            empty_password.validate(),
            Err(AuthError::InvalidCredentials)
        ));
    }

    #[test]
    fn verify_2fa_validates_six_ascii_digits() {
        let valid = Verify2faRequest {
            login_challenge_id: Uuid::new_v4(),
            code: " 042918 ".to_string(),
        };
        assert_eq!(valid.validate().unwrap(), "042918");

        for bad in ["12345", "1234567", "12ab56", ""] {
            let req = Verify2faRequest {
                login_challenge_id: Uuid::new_v4(),
                code: bad.to_string(),
            };
            assert!(matches!(req.validate(), Err(AuthError::InvalidOtpCode)));
        }
    }
}
