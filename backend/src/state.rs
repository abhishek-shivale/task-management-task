use sqlx::PgPool;

use crate::config::Config;
use crate::email::EmailClient;
use crate::redis::RedisCache;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub redis: RedisCache,
    pub email: EmailClient,
    pub config: Config,
}
