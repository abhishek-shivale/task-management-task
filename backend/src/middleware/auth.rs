use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use uuid::Uuid;

use crate::error::{AppError, AuthError};
use crate::security::jwt;
use crate::state::AppState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthUser {
    pub id: Uuid,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdminUser(pub AuthUser);

pub fn extract_bearer_token(header_value: Option<&str>) -> Result<&str, AuthError> {
    let raw = header_value.ok_or(AuthError::MissingAuthToken)?;
    let (scheme, token) = raw.split_once(' ').ok_or(AuthError::InvalidAuthToken)?;
    if !scheme.eq_ignore_ascii_case("Bearer") || token.trim().is_empty() {
        return Err(AuthError::InvalidAuthToken);
    }
    Ok(token.trim())
}

pub fn require_admin(user: AuthUser) -> Result<AdminUser, AuthError> {
    if user.role == "admin" {
        Ok(AdminUser(user))
    } else {
        Err(AuthError::Forbidden)
    }
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header_value = match parts.headers.get(AUTHORIZATION) {
            Some(value) => Some(value.to_str().map_err(|_| AuthError::InvalidAuthToken)?),
            None => None,
        };

        let token = extract_bearer_token(header_value)?;
        let claims = jwt::decode_jwt(token, &state.config.jwt_secret)?;

        Ok(Self {
            id: claims.sub,
            email: claims.email,
            role: claims.role,
        })
    }
}

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        Ok(require_admin(user)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_bearer_header() {
        assert_eq!(
            extract_bearer_token(Some("Bearer abc.def.ghi")).unwrap(),
            "abc.def.ghi"
        );
        assert_eq!(extract_bearer_token(Some("bearer tok")).unwrap(), "tok");
    }

    #[test]
    fn rejects_missing_or_invalid_bearer_header() {
        assert!(matches!(
            extract_bearer_token(None),
            Err(AuthError::MissingAuthToken)
        ));
        assert!(matches!(
            extract_bearer_token(Some("Basic abc")),
            Err(AuthError::InvalidAuthToken)
        ));
        assert!(matches!(
            extract_bearer_token(Some("Bearer   ")),
            Err(AuthError::InvalidAuthToken)
        ));
        assert!(matches!(
            extract_bearer_token(Some("tokenonly")),
            Err(AuthError::InvalidAuthToken)
        ));
    }

    #[test]
    fn requires_admin_role() {
        let admin = AuthUser {
            id: Uuid::new_v4(),
            email: "admin@example.com".into(),
            role: "admin".into(),
        };
        assert!(require_admin(admin).is_ok());

        let staff = AuthUser {
            id: Uuid::new_v4(),
            email: "jamesbond@example.com".into(),
            role: "staff".into(),
        };
        assert!(matches!(require_admin(staff), Err(AuthError::Forbidden)));
    }
}
