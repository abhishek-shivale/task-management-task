use crate::error::{DevLogsError, RedisError};
use crate::modules::dev_logs::response::DevEmailLogResponse;
use crate::redis::RedisCache;

pub const DEV_EMAIL_LOG_LATEST_KEY: &str = "dev:email_log:latest";

pub fn dev_email_log_key_for_email(email: &str) -> String {
    format!("dev:email_log:latest:{}", email.trim().to_ascii_lowercase())
}

pub struct DevLogsService {
    redis: RedisCache,
}

impl DevLogsService {
    pub fn new(redis: RedisCache) -> Self {
        Self { redis }
    }

    pub async fn cache_latest_email_log(
        &self,
        preview: &DevEmailLogResponse,
        ttl_seconds: u64,
    ) -> Result<(), RedisError> {
        self.redis
            .set_json_ex(DEV_EMAIL_LOG_LATEST_KEY, preview, ttl_seconds)
            .await?;
        let per_email_key = dev_email_log_key_for_email(&preview.recipient_email);
        self.redis
            .set_json_ex(&per_email_key, preview, ttl_seconds)
            .await?;
        Ok(())
    }

    pub async fn get_latest_email_log(
        &self,
        email_filter: Option<&str>,
    ) -> Result<DevEmailLogResponse, DevLogsError> {
        let key = match email_filter.map(str::trim).filter(|s| !s.is_empty()) {
            Some(email) => dev_email_log_key_for_email(email),
            None => DEV_EMAIL_LOG_LATEST_KEY.to_string(),
        };

        self.redis
            .get_json::<DevEmailLogResponse>(&key)
            .await?
            .ok_or(DevLogsError::NotFound)
    }
}
