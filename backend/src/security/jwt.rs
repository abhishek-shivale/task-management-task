use chrono::Utc;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AuthError, SecurityError};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct JwtClaims {
    pub sub: Uuid,
    pub email: String,
    pub role: String,
    pub iat: usize,
    pub exp: usize,
}

pub fn encode_jwt(
    user_id: Uuid,
    email: &str,
    role: &str,
    secret: &str,
    expiry_minutes: u64,
) -> Result<String, SecurityError> {
    let now = Utc::now().timestamp();
    let iat = usize::try_from(now).unwrap_or(0);
    let exp_secs = expiry_minutes.saturating_mul(60);
    let exp = iat.saturating_add(usize::try_from(exp_secs).unwrap_or(usize::MAX));

    let claims = JwtClaims {
        sub: user_id,
        email: email.to_string(),
        role: role.to_string(),
        iat,
        exp,
    };

    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|err| SecurityError::JwtEncode(err.to_string()))
}

pub fn decode_jwt(token: &str, secret: &str) -> Result<JwtClaims, AuthError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;

    let token_data = decode::<JwtClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map_err(|_| AuthError::InvalidAuthToken)?;

    Ok(token_data.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_decodes_jwt_roundtrip() {
        let user_id = Uuid::new_v4();
        let token = encode_jwt(user_id, "admin@example.com", "admin", "secret-key", 60)
            .expect("encode jwt");
        let claims = decode_jwt(&token, "secret-key").expect("decode jwt");

        assert_eq!(claims.sub, user_id);
        assert_eq!(claims.email, "admin@example.com");
        assert_eq!(claims.role, "admin");
        assert!(claims.exp > claims.iat);
    }

    #[test]
    fn rejects_wrong_secret() {
        let token = encode_jwt(Uuid::new_v4(), "a@b.com", "staff", "secret-a", 60).unwrap();
        let err = decode_jwt(&token, "secret-b").expect_err("wrong secret should fail");
        assert!(matches!(err, AuthError::InvalidAuthToken));
    }

    #[test]
    fn rejects_expired_token() {
        let now = Utc::now().timestamp() as usize;
        let claims = JwtClaims {
            sub: Uuid::new_v4(),
            email: "expired@example.com".to_string(),
            role: "staff".to_string(),
            iat: now.saturating_sub(600),
            exp: now.saturating_sub(120),
        };
        let token = encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(b"secret-key"),
        )
        .unwrap();

        let err = decode_jwt(&token, "secret-key").expect_err("expired token should fail");
        assert!(matches!(err, AuthError::InvalidAuthToken));
    }

    #[test]
    fn rejects_malformed_token() {
        let err = decode_jwt("not.a.jwt", "secret-key").expect_err("malformed token should fail");
        assert!(matches!(err, AuthError::InvalidAuthToken));
    }
}
