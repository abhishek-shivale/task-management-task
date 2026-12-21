use redis::AsyncCommands;
use redis::aio::ConnectionManager;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::RedisError;

#[derive(Clone)]
pub struct RedisCache {
    conn: ConnectionManager,
}

impl RedisCache {
    pub async fn connect(redis_url: &str) -> Result<Self, RedisError> {
        let client = redis::Client::open(redis_url).map_err(RedisError::Connect)?;
        let conn = ConnectionManager::new(client)
            .await
            .map_err(RedisError::Connect)?;
        Ok(Self { conn })
    }

    pub async fn get_json<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, RedisError> {
        let mut conn = self.conn.clone();
        let raw: Option<String> = conn.get(key).await.map_err(RedisError::Command)?;
        match raw {
            Some(payload) => serde_json::from_str::<T>(&payload)
                .map(Some)
                .map_err(|source| RedisError::Deserialize {
                    key: key.to_string(),
                    source,
                }),
            None => Ok(None),
        }
    }

    pub async fn set_json_ex<T: Serialize>(
        &self,
        key: &str,
        value: &T,
        ttl_seconds: u64,
    ) -> Result<(), RedisError> {
        let payload = serde_json::to_string(value).map_err(|source| RedisError::Serialize {
            key: key.to_string(),
            source,
        })?;
        let mut conn = self.conn.clone();
        let _: () = conn
            .set_ex(key, payload, ttl_seconds)
            .await
            .map_err(RedisError::Command)?;
        Ok(())
    }

    pub async fn drop_key(&self, key: &str) -> Result<(), RedisError> {
        let mut conn = self.conn.clone();
        let _: u64 = conn.del(key).await.map_err(RedisError::Command)?;
        Ok(())
    }
}
