use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::DbError;

#[derive(Debug, Clone, FromRow)]
pub struct SeedUserRecord {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub role: String,
}

#[derive(Clone)]
pub struct SeedRepository {
    pool: PgPool,
}

impl SeedRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_user_by_email(&self, email: &str) -> Result<Option<SeedUserRecord>, DbError> {
        let user = sqlx::query_as::<_, SeedUserRecord>(
            r#"
            SELECT id, full_name, email, role
            FROM users
            WHERE email = $1
            "#,
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn insert_user(
        &self,
        full_name: &str,
        email: &str,
        hashed_password: &str,
        role: &str,
    ) -> Result<Option<SeedUserRecord>, DbError> {
        let id = Uuid::new_v4();
        let inserted = sqlx::query_as::<_, SeedUserRecord>(
            r#"
            INSERT INTO users (id, full_name, email, hashed_password, role)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (email) DO NOTHING
            RETURNING id, full_name, email, role
            "#,
        )
        .bind(id)
        .bind(full_name)
        .bind(email)
        .bind(hashed_password)
        .bind(role)
        .fetch_optional(&self.pool)
        .await?;

        Ok(inserted)
    }
}
