use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::DbError;

#[derive(Debug, Clone, FromRow)]
pub struct AuthUserRecord {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub hashed_password: String,
    pub role: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct UserProfileRecord {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct LoginChallengeRecord {
    pub id: Uuid,
    pub user_id: Uuid,
    pub code_hash: String,
    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
    pub attempts: i32,
}

#[derive(Clone)]
pub struct AuthRepository {
    pool: PgPool,
}

impl AuthRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_user_by_email(&self, email: &str) -> Result<Option<AuthUserRecord>, DbError> {
        let user = sqlx::query_as::<_, AuthUserRecord>(
            r#"
            SELECT id, full_name, email, hashed_password, role
            FROM users
            WHERE LOWER(email) = LOWER($1)
            "#,
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn find_user_by_id(
        &self,
        user_id: Uuid,
    ) -> Result<Option<UserProfileRecord>, DbError> {
        let user = sqlx::query_as::<_, UserProfileRecord>(
            r#"
            SELECT id, full_name, email, role
            FROM users
            WHERE id = $1
            "#,
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn insert_login_challenge(
        &self,
        id: Uuid,
        user_id: Uuid,
        code_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> Result<DateTime<Utc>, DbError> {
        let row: (DateTime<Utc>,) = sqlx::query_as(
            r#"
            INSERT INTO login_challenges (id, user_id, code_hash, expires_at, used_at, attempts)
            VALUES ($1, $2, $3, $4, NULL, 0)
            RETURNING created_at
            "#,
        )
        .bind(id)
        .bind(user_id)
        .bind(code_hash)
        .bind(expires_at)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.0)
    }

    pub async fn insert_email_log(
        &self,
        user_id: Uuid,
        challenge_id: Uuid,
        recipient_email: &str,
        subject: &str,
        provider: &str,
        status: &str,
    ) -> Result<(), DbError> {
        let id = Uuid::new_v4();
        sqlx::query(
            r#"
            INSERT INTO email_logs (id, user_id, challenge_id, recipient_email, subject, provider, status)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(id)
        .bind(user_id)
        .bind(challenge_id)
        .bind(recipient_email)
        .bind(subject)
        .bind(provider)
        .bind(status)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn find_login_challenge_by_id(
        &self,
        challenge_id: Uuid,
    ) -> Result<Option<LoginChallengeRecord>, DbError> {
        let challenge = sqlx::query_as::<_, LoginChallengeRecord>(
            r#"
            SELECT id, user_id, code_hash, expires_at, used_at, attempts
            FROM login_challenges
            WHERE id = $1
            "#,
        )
        .bind(challenge_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(challenge)
    }

    pub async fn increment_challenge_attempts(&self, challenge_id: Uuid) -> Result<(), DbError> {
        sqlx::query(
            r#"
            UPDATE login_challenges
            SET attempts = attempts + 1
            WHERE id = $1
            "#,
        )
        .bind(challenge_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn mark_challenge_used(&self, challenge_id: Uuid) -> Result<bool, DbError> {
        let updated: Option<(Uuid,)> = sqlx::query_as(
            r#"
            UPDATE login_challenges
            SET used_at = NOW()
            WHERE id = $1 AND used_at IS NULL AND expires_at > NOW()
            RETURNING id
            "#,
        )
        .bind(challenge_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(updated.is_some())
    }
}
