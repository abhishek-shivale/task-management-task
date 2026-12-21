use crate::error::{SecurityError, SeedError};
use crate::modules::seed::repository::SeedRepository;
use crate::modules::seed::request::SeedUsersRequest;
use crate::modules::seed::response::{SeedUsersResponse, SeededUserResponse};
use crate::security::password;

struct SeedUserSpec {
    full_name: &'static str,
    email: &'static str,
    role: &'static str,
}

const DEFAULT_SEED_USERS: [SeedUserSpec; 2] = [
    SeedUserSpec {
        full_name: "Admin User",
        email: "admin@example.com",
        role: "admin",
    },
    SeedUserSpec {
        full_name: "James Bond",
        email: "jamesbond@example.com",
        role: "staff",
    },
];

pub struct SeedService {
    repository: SeedRepository,
}

impl SeedService {
    pub fn new(repository: SeedRepository) -> Self {
        Self { repository }
    }

    pub async fn seed_users(
        &self,
        request: SeedUsersRequest,
    ) -> Result<SeedUsersResponse, SeedError> {
        request.validate()?;
        let password_plain = request.resolved_password().to_string();

        let mut results = Vec::with_capacity(DEFAULT_SEED_USERS.len());
        let mut cached_hash: Option<String> = None;

        for spec in DEFAULT_SEED_USERS {
            if let Some(existing) = self.repository.find_user_by_email(spec.email).await? {
                results.push(SeededUserResponse {
                    id: existing.id,
                    full_name: existing.full_name,
                    email: existing.email,
                    role: existing.role,
                    created: false,
                });
                continue;
            }

            let hashed_password = match &cached_hash {
                Some(hash) => hash.clone(),
                None => {
                    let raw = password_plain.clone();
                    let hash = tokio::task::spawn_blocking(move || password::hash_password(&raw))
                        .await
                        .map_err(SecurityError::from)??;
                    cached_hash = Some(hash.clone());
                    hash
                }
            };

            match self
                .repository
                .insert_user(spec.full_name, spec.email, &hashed_password, spec.role)
                .await?
            {
                Some(inserted) => {
                    results.push(SeededUserResponse {
                        id: inserted.id,
                        full_name: inserted.full_name,
                        email: inserted.email,
                        role: inserted.role,
                        created: true,
                    });
                }
                None => {
                    // Concurrent request inserted the user between lookup and insert.
                    let existing = self
                        .repository
                        .find_user_by_email(spec.email)
                        .await?
                        .ok_or_else(|| SeedError::MissingUserAfterConflict {
                            email: spec.email.to_string(),
                        })?;
                    results.push(SeededUserResponse {
                        id: existing.id,
                        full_name: existing.full_name,
                        email: existing.email,
                        role: existing.role,
                        created: false,
                    });
                }
            }
        }

        Ok(SeedUsersResponse {
            message: "Seed users ensured successfully".to_string(),
            users: results,
        })
    }
}
