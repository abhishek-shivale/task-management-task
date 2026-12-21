use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::{DbError, TaskError};
use crate::modules::task::request::{ValidatedCreateTask, ValidatedUpdateTask};

#[derive(Debug, Clone, FromRow)]
pub struct UserSummaryRecord {
    pub id: Uuid,
    pub full_name: String,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct TaskDetailRecord {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub status: String,
    pub priority: String,
    pub created_by_id: Uuid,
    pub assigned_to_id: Option<Uuid>,
    pub assigned_to: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct MyTaskRecord {
    pub id: Uuid,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub assigned_to: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct TaskAssigneeSnapshot {
    pub id: Uuid,
    pub assigned_to_id: Option<Uuid>,
}

#[derive(Clone)]
pub struct TaskRepository {
    pool: PgPool,
}

impl TaskRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn list_users(&self) -> Result<Vec<UserSummaryRecord>, DbError> {
        let users = sqlx::query_as::<_, UserSummaryRecord>(
            r#"
            SELECT id, full_name, email, role
            FROM users
            ORDER BY created_at ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(users)
    }

    pub async fn find_user_by_id(
        &self,
        user_id: Uuid,
    ) -> Result<Option<UserSummaryRecord>, DbError> {
        let user = sqlx::query_as::<_, UserSummaryRecord>(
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

    pub async fn find_user_by_email(
        &self,
        email: &str,
    ) -> Result<Option<UserSummaryRecord>, DbError> {
        let user = sqlx::query_as::<_, UserSummaryRecord>(
            r#"
            SELECT id, full_name, email, role
            FROM users
            WHERE LOWER(email) = LOWER($1)
            "#,
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;

        Ok(user)
    }

    pub async fn list_tasks(&self) -> Result<Vec<TaskDetailRecord>, DbError> {
        let tasks = sqlx::query_as::<_, TaskDetailRecord>(
            r#"
            SELECT
                t.id,
                t.title,
                t.description,
                t.status,
                t.priority,
                t.created_by_id,
                t.assigned_to_id,
                u.email AS assigned_to,
                t.created_at,
                t.updated_at
            FROM tasks t
            LEFT JOIN users u ON u.id = t.assigned_to_id
            ORDER BY t.created_at ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(tasks)
    }

    pub async fn find_task_by_id(
        &self,
        task_id: Uuid,
    ) -> Result<Option<TaskDetailRecord>, DbError> {
        let task = sqlx::query_as::<_, TaskDetailRecord>(
            r#"
            SELECT
                t.id,
                t.title,
                t.description,
                t.status,
                t.priority,
                t.created_by_id,
                t.assigned_to_id,
                u.email AS assigned_to,
                t.created_at,
                t.updated_at
            FROM tasks t
            LEFT JOIN users u ON u.id = t.assigned_to_id
            WHERE t.id = $1
            "#,
        )
        .bind(task_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(task)
    }

    pub async fn create_task(
        &self,
        created_by_id: Uuid,
        input: &ValidatedCreateTask,
    ) -> Result<TaskDetailRecord, DbError> {
        let id = Uuid::new_v4();
        let inserted: (Uuid,) = sqlx::query_as(
            r#"
            INSERT INTO tasks (id, title, description, status, priority, created_by_id, assigned_to_id)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id
            "#,
        )
        .bind(id)
        .bind(&input.title)
        .bind(&input.description)
        .bind(&input.status)
        .bind(&input.priority)
        .bind(created_by_id)
        .bind(input.assigned_to_id)
        .fetch_one(&self.pool)
        .await?;

        let record = sqlx::query_as::<_, TaskDetailRecord>(
            r#"
            SELECT
                t.id,
                t.title,
                t.description,
                t.status,
                t.priority,
                t.created_by_id,
                t.assigned_to_id,
                u.email AS assigned_to,
                t.created_at,
                t.updated_at
            FROM tasks t
            LEFT JOIN users u ON u.id = t.assigned_to_id
            WHERE t.id = $1
            "#,
        )
        .bind(inserted.0)
        .fetch_one(&self.pool)
        .await?;

        Ok(record)
    }

    /// Assigns all specified tasks to `assignee_id` inside a transaction.
    /// Returns the list of distinct previous assignee IDs (if any) for cache invalidation.
    pub async fn assign_tasks_tx(
        &self,
        task_ids: &[Uuid],
        assignee_id: Uuid,
    ) -> Result<Vec<Uuid>, TaskError> {
        let mut tx = self.pool.begin().await.map_err(DbError::from)?;

        let existing = sqlx::query_as::<_, TaskAssigneeSnapshot>(
            r#"
            SELECT id, assigned_to_id
            FROM tasks
            WHERE id = ANY($1)
            FOR UPDATE
            "#,
        )
        .bind(task_ids)
        .fetch_all(&mut *tx)
        .await
        .map_err(DbError::from)?;

        if existing.len() != task_ids.len() {
            tx.rollback().await.map_err(DbError::from)?;
            return Err(TaskError::NotFound);
        }

        let previous_assignees: Vec<Uuid> = existing
            .into_iter()
            .filter_map(|row| row.assigned_to_id)
            .collect();

        sqlx::query(
            r#"
            UPDATE tasks
            SET assigned_to_id = $1, updated_at = NOW()
            WHERE id = ANY($2)
            "#,
        )
        .bind(assignee_id)
        .bind(task_ids)
        .execute(&mut *tx)
        .await
        .map_err(DbError::from)?;

        tx.commit().await.map_err(DbError::from)?;
        Ok(previous_assignees)
    }

    pub async fn update_task(
        &self,
        task_id: Uuid,
        input: &ValidatedUpdateTask,
    ) -> Result<Option<TaskDetailRecord>, DbError> {
        let updated: Option<(Uuid,)> = sqlx::query_as(
            r#"
            UPDATE tasks
            SET
                title = COALESCE($2, title),
                description = COALESCE($3, description),
                status = COALESCE($4, status),
                priority = COALESCE($5, priority),
                assigned_to_id = COALESCE($6, assigned_to_id),
                updated_at = NOW()
            WHERE id = $1
            RETURNING id
            "#,
        )
        .bind(task_id)
        .bind(&input.title)
        .bind(&input.description)
        .bind(&input.status)
        .bind(&input.priority)
        .bind(input.assigned_to_id)
        .fetch_optional(&self.pool)
        .await?;

        let Some((id,)) = updated else {
            return Ok(None);
        };

        let record = sqlx::query_as::<_, TaskDetailRecord>(
            r#"
            SELECT
                t.id,
                t.title,
                t.description,
                t.status,
                t.priority,
                t.created_by_id,
                t.assigned_to_id,
                u.email AS assigned_to,
                t.created_at,
                t.updated_at
            FROM tasks t
            LEFT JOIN users u ON u.id = t.assigned_to_id
            WHERE t.id = $1
            "#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(Some(record))
    }

    pub async fn list_tasks_for_user(&self, user_id: Uuid) -> Result<Vec<MyTaskRecord>, DbError> {
        let tasks = sqlx::query_as::<_, MyTaskRecord>(
            r#"
            SELECT
                t.id,
                t.title,
                t.status,
                t.priority,
                u.email AS assigned_to
            FROM tasks t
            INNER JOIN users u ON u.id = t.assigned_to_id
            WHERE t.assigned_to_id = $1
            ORDER BY t.created_at ASC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(tasks)
    }
}
