use std::collections::HashSet;

use uuid::Uuid;

use crate::error::TaskError;
use crate::modules::task::repository::{TaskDetailRecord, TaskRepository};
use crate::modules::task::request::{
    AssignTasksRequest, AssigneeLookup, CreateTaskRequest, UpdateTaskRequest,
};
use crate::modules::task::response::{
    AssignTasksResponse, CacheMetadataResponse, CreatedTaskResponse, MyTaskItemResponse,
    MyTasksResponse, MyTasksSummaryResponse, MyTasksUserResponse, TaskDetailResponse,
    TasksListResponse, UserListItemResponse, UsersListResponse,
};
use crate::redis::RedisCache;

const MY_TASKS_CACHE_TTL_SECONDS: u64 = 300;

pub fn user_tasks_cache_key(user_id: Uuid) -> String {
    format!("tasks:my:{user_id}")
}

fn map_task_detail(record: TaskDetailRecord) -> TaskDetailResponse {
    TaskDetailResponse {
        id: record.id,
        title: record.title,
        description: record.description,
        status: record.status,
        priority: record.priority,
        created_by_id: record.created_by_id,
        assigned_to_id: record.assigned_to_id,
        assigned_to: record.assigned_to,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

pub struct TaskService {
    repository: TaskRepository,
    redis: RedisCache,
}

impl TaskService {
    pub fn new(repository: TaskRepository, redis: RedisCache) -> Self {
        Self { repository, redis }
    }

    pub async fn list_users(&self) -> Result<UsersListResponse, TaskError> {
        let users = self
            .repository
            .list_users()
            .await?
            .into_iter()
            .map(|u| UserListItemResponse {
                id: u.id,
                full_name: u.full_name,
                email: u.email,
                role: u.role,
            })
            .collect();

        Ok(UsersListResponse { users })
    }

    pub async fn list_tasks(&self) -> Result<TasksListResponse, TaskError> {
        let tasks: Vec<TaskDetailResponse> = self
            .repository
            .list_tasks()
            .await?
            .into_iter()
            .map(map_task_detail)
            .collect();
        let total = tasks.len();

        Ok(TasksListResponse { tasks, total })
    }

    pub async fn create_task(
        &self,
        admin_id: Uuid,
        request: CreateTaskRequest,
    ) -> Result<CreatedTaskResponse, TaskError> {
        let input = request.validate()?;

        if let Some(assignee_id) = input.assigned_to_id {
            self.repository
                .find_user_by_id(assignee_id)
                .await?
                .ok_or(TaskError::AssigneeNotFound)?;
        }

        let created = self.repository.create_task(admin_id, &input).await?;

        if let Some(assignee_id) = created.assigned_to_id {
            self.drop_user_caches([assignee_id]).await?;
        }

        Ok(CreatedTaskResponse(map_task_detail(created)))
    }

    pub async fn assign_tasks(
        &self,
        request: AssignTasksRequest,
    ) -> Result<AssignTasksResponse, TaskError> {
        let input = request.validate()?;

        let assignee = match input.assignee {
            AssigneeLookup::ById(id) => self.repository.find_user_by_id(id).await?,
            AssigneeLookup::ByEmail(email) => self.repository.find_user_by_email(&email).await?,
        }
        .ok_or(TaskError::AssigneeNotFound)?;

        let previous_assignees = self
            .repository
            .assign_tasks_tx(&input.task_ids, assignee.id)
            .await?;

        let mut affected_users: HashSet<Uuid> = previous_assignees.into_iter().collect();
        affected_users.insert(assignee.id);
        self.drop_user_caches(affected_users).await?;

        Ok(AssignTasksResponse {
            message: "Tasks assigned successfully".to_string(),
            assigned_to: assignee.email,
            assigned_count: input.task_ids.len(),
            task_ids: input.task_ids,
        })
    }

    pub async fn update_task(
        &self,
        task_id: Uuid,
        request: UpdateTaskRequest,
    ) -> Result<TaskDetailResponse, TaskError> {
        let input = request.validate()?;

        let existing = self
            .repository
            .find_task_by_id(task_id)
            .await?
            .ok_or(TaskError::NotFound)?;

        if let Some(new_assignee_id) = input.assigned_to_id {
            self.repository
                .find_user_by_id(new_assignee_id)
                .await?
                .ok_or(TaskError::AssigneeNotFound)?;
        }

        let updated = self
            .repository
            .update_task(task_id, &input)
            .await?
            .ok_or(TaskError::NotFound)?;

        let mut affected_users = HashSet::new();
        if let Some(old_id) = existing.assigned_to_id {
            affected_users.insert(old_id);
        }
        if let Some(new_id) = updated.assigned_to_id {
            affected_users.insert(new_id);
        }
        self.drop_user_caches(affected_users).await?;

        Ok(map_task_detail(updated))
    }

    pub async fn view_my_tasks(
        &self,
        user_id: Uuid,
        email: String,
        role: String,
    ) -> Result<MyTasksResponse, TaskError> {
        let cache_key = user_tasks_cache_key(user_id);

        if let Some(cached_tasks) = self
            .redis
            .get_json::<Vec<MyTaskItemResponse>>(&cache_key)
            .await?
        {
            let total = cached_tasks.len();
            return Ok(MyTasksResponse {
                user: MyTasksUserResponse { email, role },
                tasks: cached_tasks,
                summary: MyTasksSummaryResponse {
                    total_assigned_tasks: total,
                },
                cache: CacheMetadataResponse { hit: true },
            });
        }

        let tasks: Vec<MyTaskItemResponse> = self
            .repository
            .list_tasks_for_user(user_id)
            .await?
            .into_iter()
            .map(|t| MyTaskItemResponse {
                id: t.id,
                title: t.title,
                status: t.status,
                priority: t.priority,
                assigned_to: t.assigned_to,
            })
            .collect();

        self.redis
            .set_json_ex(&cache_key, &tasks, MY_TASKS_CACHE_TTL_SECONDS)
            .await?;

        let total = tasks.len();
        Ok(MyTasksResponse {
            user: MyTasksUserResponse { email, role },
            tasks,
            summary: MyTasksSummaryResponse {
                total_assigned_tasks: total,
            },
            cache: CacheMetadataResponse { hit: false },
        })
    }

    async fn drop_user_caches<I>(&self, user_ids: I) -> Result<(), TaskError>
    where
        I: IntoIterator<Item = Uuid>,
    {
        for uid in user_ids {
            self.redis.drop_key(&user_tasks_cache_key(uid)).await?;
        }
        Ok(())
    }
}
