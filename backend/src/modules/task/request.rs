use std::collections::HashSet;

use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::TaskError;

const MAX_TITLE_LEN: usize = 200;
const VALID_STATUSES: [&str; 3] = ["todo", "in_progress", "done"];
const VALID_PRIORITIES: [&str; 3] = ["low", "medium", "high"];

pub fn validate_title(title: &str) -> Result<String, TaskError> {
    let trimmed = title.trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_TITLE_LEN {
        return Err(TaskError::InvalidTitle);
    }
    Ok(trimmed.to_string())
}

pub fn validate_status(status: &str) -> Result<String, TaskError> {
    let normalized = status.trim().to_ascii_lowercase();
    if VALID_STATUSES.contains(&normalized.as_str()) {
        Ok(normalized)
    } else {
        Err(TaskError::InvalidStatus)
    }
}

pub fn validate_priority(priority: &str) -> Result<String, TaskError> {
    let normalized = priority.trim().to_ascii_lowercase();
    if VALID_PRIORITIES.contains(&normalized.as_str()) {
        Ok(normalized)
    } else {
        Err(TaskError::InvalidPriority)
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTaskRequest {
    #[schema(example = "Review Q4 security checklist")]
    pub title: String,
    #[serde(default)]
    #[schema(example = "Verify all 2FA and RBAC controls")]
    pub description: Option<String>,
    #[serde(default)]
    #[schema(example = "high")]
    pub priority: Option<String>,
    #[serde(default)]
    #[schema(example = "todo")]
    pub status: Option<String>,
    #[serde(default)]
    pub assigned_to_id: Option<Uuid>,
}

#[derive(Debug)]
pub struct ValidatedCreateTask {
    pub title: String,
    pub description: String,
    pub priority: String,
    pub status: String,
    pub assigned_to_id: Option<Uuid>,
}

impl CreateTaskRequest {
    pub fn validate(self) -> Result<ValidatedCreateTask, TaskError> {
        let title = validate_title(&self.title)?;
        let description = self.description.unwrap_or_default().trim().to_string();
        let priority = match self.priority.as_deref() {
            Some(p) => validate_priority(p)?,
            None => "medium".to_string(),
        };
        let status = match self.status.as_deref() {
            Some(s) => validate_status(s)?,
            None => "todo".to_string(),
        };

        Ok(ValidatedCreateTask {
            title,
            description,
            priority,
            status,
            assigned_to_id: self.assigned_to_id,
        })
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AssignTasksRequest {
    pub task_ids: Vec<Uuid>,
    #[serde(default)]
    #[schema(example = "jamesbond@example.com")]
    pub assigned_to_email: Option<String>,
    #[serde(default)]
    pub assigned_to_id: Option<Uuid>,
}

#[derive(Debug)]
pub enum AssigneeLookup {
    ById(Uuid),
    ByEmail(String),
}

#[derive(Debug)]
pub struct ValidatedAssignTasks {
    pub task_ids: Vec<Uuid>,
    pub assignee: AssigneeLookup,
}

impl AssignTasksRequest {
    pub fn validate(self) -> Result<ValidatedAssignTasks, TaskError> {
        let mut seen = HashSet::new();
        let mut task_ids = Vec::with_capacity(self.task_ids.len());
        for id in self.task_ids {
            if seen.insert(id) {
                task_ids.push(id);
            }
        }

        if task_ids.is_empty() {
            return Err(TaskError::EmptyTaskIds);
        }

        let assignee = if let Some(id) = self.assigned_to_id {
            AssigneeLookup::ById(id)
        } else if let Some(email) = self
            .assigned_to_email
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            AssigneeLookup::ByEmail(email.to_ascii_lowercase())
        } else {
            return Err(TaskError::EmptyAssignment);
        };

        Ok(ValidatedAssignTasks { task_ids, assignee })
    }
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct UpdateTaskRequest {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub priority: Option<String>,
    #[serde(default)]
    pub assigned_to_id: Option<Uuid>,
}

#[derive(Debug)]
pub struct ValidatedUpdateTask {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub priority: Option<String>,
    pub assigned_to_id: Option<Uuid>,
}

impl UpdateTaskRequest {
    pub fn validate(self) -> Result<ValidatedUpdateTask, TaskError> {
        let title = match self.title.as_deref() {
            Some(t) => Some(validate_title(t)?),
            None => None,
        };
        let description = self.description.map(|d| d.trim().to_string());
        let status = match self.status.as_deref() {
            Some(s) => Some(validate_status(s)?),
            None => None,
        };
        let priority = match self.priority.as_deref() {
            Some(p) => Some(validate_priority(p)?),
            None => None,
        };

        Ok(ValidatedUpdateTask {
            title,
            description,
            status,
            priority,
            assigned_to_id: self.assigned_to_id,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_task_defaults_and_normalizes() {
        let req = CreateTaskRequest {
            title: "  Deploy API  ".into(),
            description: None,
            priority: None,
            status: None,
            assigned_to_id: None,
        };
        let valid = req.validate().unwrap();
        assert_eq!(valid.title, "Deploy API");
        assert_eq!(valid.description, "");
        assert_eq!(valid.priority, "medium");
        assert_eq!(valid.status, "todo");
    }

    #[test]
    fn create_task_rejects_invalid_fields() {
        let empty_title = CreateTaskRequest {
            title: "   ".into(),
            description: None,
            priority: None,
            status: None,
            assigned_to_id: None,
        };
        assert!(matches!(
            empty_title.validate(),
            Err(TaskError::InvalidTitle)
        ));

        let long_title = CreateTaskRequest {
            title: "x".repeat(201),
            description: None,
            priority: None,
            status: None,
            assigned_to_id: None,
        };
        assert!(matches!(
            long_title.validate(),
            Err(TaskError::InvalidTitle)
        ));

        let bad_priority = CreateTaskRequest {
            title: "Valid".into(),
            description: None,
            priority: Some("urgent".into()),
            status: None,
            assigned_to_id: None,
        };
        assert!(matches!(
            bad_priority.validate(),
            Err(TaskError::InvalidPriority)
        ));

        let bad_status = CreateTaskRequest {
            title: "Valid".into(),
            description: None,
            priority: Some("high".into()),
            status: Some("blocked".into()),
            assigned_to_id: None,
        };
        assert!(matches!(
            bad_status.validate(),
            Err(TaskError::InvalidStatus)
        ));
    }

    #[test]
    fn assign_tasks_deduplicates_and_validates() {
        let id1 = Uuid::new_v4();
        let id2 = Uuid::new_v4();
        let req = AssignTasksRequest {
            task_ids: vec![id1, id2, id1],
            assigned_to_email: Some("  JamesBond@Example.com ".into()),
            assigned_to_id: None,
        };
        let valid = req.validate().unwrap();
        assert_eq!(valid.task_ids, vec![id1, id2]);
        assert!(
            matches!(valid.assignee, AssigneeLookup::ByEmail(e) if e == "jamesbond@example.com")
        );

        let empty_ids = AssignTasksRequest {
            task_ids: vec![],
            assigned_to_email: Some("a@b.com".into()),
            assigned_to_id: None,
        };
        assert!(matches!(empty_ids.validate(), Err(TaskError::EmptyTaskIds)));

        let missing_assignee = AssignTasksRequest {
            task_ids: vec![id1],
            assigned_to_email: Some("   ".into()),
            assigned_to_id: None,
        };
        assert!(matches!(
            missing_assignee.validate(),
            Err(TaskError::EmptyAssignment)
        ));
    }

    #[test]
    fn update_task_validates_provided_fields() {
        let valid = UpdateTaskRequest {
            title: Some("  Updated  ".into()),
            status: Some("IN_PROGRESS".into()),
            priority: Some("LOW".into()),
            description: None,
            assigned_to_id: None,
        }
        .validate()
        .unwrap();
        assert_eq!(valid.title.as_deref(), Some("Updated"));
        assert_eq!(valid.status.as_deref(), Some("in_progress"));
        assert_eq!(valid.priority.as_deref(), Some("low"));

        let invalid = UpdateTaskRequest {
            status: Some("archived".into()),
            ..Default::default()
        };
        assert!(matches!(invalid.validate(), Err(TaskError::InvalidStatus)));
    }
}
