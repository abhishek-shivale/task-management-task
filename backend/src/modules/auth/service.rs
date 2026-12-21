use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::config::Config;
use crate::email::EmailClient;
use crate::error::{AuthError, SecurityError};
use crate::modules::auth::repository::AuthRepository;
use crate::modules::auth::request::{LoginRequest, Verify2faRequest};
use crate::modules::auth::response::{AuthUserResponse, LoginResponse, Verify2faResponse};
use crate::modules::dev_logs::response::DevEmailLogResponse;
use crate::modules::dev_logs::service::DevLogsService;
use crate::redis::RedisCache;
use crate::security::{jwt, otp, password};

const MAX_OTP_ATTEMPTS: i32 = 5;
const OTP_EMAIL_SUBJECT: &str = "Your Task Management 2FA Verification Code";

pub struct AuthService {
    repository: AuthRepository,
    redis: RedisCache,
    email: EmailClient,
    config: Config,
}

impl AuthService {
    pub fn new(
        repository: AuthRepository,
        redis: RedisCache,
        email: EmailClient,
        config: Config,
    ) -> Self {
        Self {
            repository,
            redis,
            email,
            config,
        }
    }

    pub async fn login(&self, request: LoginRequest) -> Result<LoginResponse, AuthError> {
        let email = request.validate()?;
        let user = self
            .repository
            .find_user_by_email(&email)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;

        let plain_password = request.password;
        let stored_hash = user.hashed_password.clone();
        let password_ok = tokio::task::spawn_blocking(move || {
            password::verify_password(&plain_password, &stored_hash)
        })
        .await
        .map_err(SecurityError::from)??;

        if !password_ok {
            return Err(AuthError::InvalidCredentials);
        }

        let challenge_id = Uuid::new_v4();
        let code = otp::generate_otp_code();
        let code_hash = otp::hash_otp_code(challenge_id, &code, &self.config.otp_secret)?;

        let expiry_secs = self.config.otp_expiry_seconds;
        let expiry_secs_i64 = i64::try_from(expiry_secs).unwrap_or(300);
        let expires_at = Utc::now() + Duration::seconds(expiry_secs_i64);

        let created_at = self
            .repository
            .insert_login_challenge(challenge_id, user.id, &code_hash, expires_at)
            .await?;

        let email_body = format!(
            "Hello {},\n\nYour 2FA verification code is: {}\n\nThis code will expire in {} minutes.\nIf you did not request this login, you can ignore this email.",
            user.full_name,
            code,
            expiry_secs.div_ceil(60)
        );

        self.email
            .send_plain_text(&user.email, OTP_EMAIL_SUBJECT, &email_body)
            .await?;

        self.repository
            .insert_email_log(
                user.id,
                challenge_id,
                &user.email,
                OTP_EMAIL_SUBJECT,
                self.email.provider(),
                "sent",
            )
            .await?;

        if self.config.dev_mode {
            tracing::info!(
                email = %user.email,
                challenge_id = %challenge_id,
                verification_code = %code,
                "DEV_MODE: 2FA verification code generated"
            );

            let preview = DevEmailLogResponse {
                challenge_id,
                recipient_email: user.email.clone(),
                subject: OTP_EMAIL_SUBJECT.to_string(),
                verification_code: code,
                provider: self.email.provider().to_string(),
                expires_at,
                created_at,
            };

            let dev_logs = DevLogsService::new(self.redis.clone());
            dev_logs
                .cache_latest_email_log(&preview, expiry_secs)
                .await?;
        }

        Ok(LoginResponse {
            login_challenge_id: challenge_id,
            expires_in_seconds: expiry_secs,
            message: "Verification code sent to email".to_string(),
        })
    }

    pub async fn verify_2fa(
        &self,
        request: Verify2faRequest,
    ) -> Result<Verify2faResponse, AuthError> {
        let code = request.validate()?;
        let challenge = self
            .repository
            .find_login_challenge_by_id(request.login_challenge_id)
            .await?
            .ok_or(AuthError::ChallengeNotFound)?;

        if challenge.used_at.is_some() {
            return Err(AuthError::ChallengeAlreadyUsed);
        }

        if challenge.expires_at <= Utc::now() {
            return Err(AuthError::ChallengeExpired);
        }

        if challenge.attempts >= MAX_OTP_ATTEMPTS {
            return Err(AuthError::TooManyAttempts);
        }

        let valid = otp::verify_otp_code(
            challenge.id,
            code,
            &challenge.code_hash,
            &self.config.otp_secret,
        )?;

        if !valid {
            self.repository
                .increment_challenge_attempts(challenge.id)
                .await?;
            return Err(AuthError::InvalidOtpCode);
        }

        let marked = self.repository.mark_challenge_used(challenge.id).await?;
        if !marked {
            return Err(AuthError::ChallengeAlreadyUsed);
        }

        let user = self
            .repository
            .find_user_by_id(challenge.user_id)
            .await?
            .ok_or(AuthError::ChallengeNotFound)?;

        let access_token = jwt::encode_jwt(
            user.id,
            &user.email,
            &user.role,
            &self.config.jwt_secret,
            self.config.jwt_expiry_minutes,
        )?;

        Ok(Verify2faResponse {
            access_token,
            token_type: "Bearer".to_string(),
            expires_in_seconds: self.config.jwt_expiry_minutes.saturating_mul(60),
            user: AuthUserResponse {
                id: user.id,
                full_name: user.full_name,
                email: user.email,
                role: user.role,
            },
        })
    }

    pub async fn me(&self, user_id: Uuid) -> Result<AuthUserResponse, AuthError> {
        let user = self
            .repository
            .find_user_by_id(user_id)
            .await?
            .ok_or(AuthError::InvalidAuthToken)?;

        Ok(AuthUserResponse {
            id: user.id,
            full_name: user.full_name,
            email: user.email,
            role: user.role,
        })
    }
}
