use axum::body::Bytes;
use axum::extract::{FromRequest, Request};
use serde::de::DeserializeOwned;

use crate::error::{AppError, RequestError};

/// JSON extractor that requires a non-empty valid JSON body and maps body-read or
/// parse errors into `RequestError` -> `AppError` without leaking parser internals.
#[derive(Debug)]
pub struct SafeJson<T>(pub T);

impl<S, T> FromRequest<S> for SafeJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let bytes = Bytes::from_request(req, state)
            .await
            .map_err(|err| RequestError::BodyRead(err.to_string()))?;

        let value = serde_json::from_slice::<T>(&bytes)
            .map_err(|err| RequestError::InvalidJson(err.to_string()))?;

        Ok(Self(value))
    }
}

/// JSON extractor that accepts an empty (or whitespace-only) body as `T::default()`
/// and maps malformed JSON errors into `RequestError` -> `AppError` without leaking parser internals.
#[derive(Debug)]
pub struct OptionalJson<T>(pub T);

impl<S, T> FromRequest<S> for OptionalJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Default,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let bytes = Bytes::from_request(req, state)
            .await
            .map_err(|err| RequestError::BodyRead(err.to_string()))?;

        if bytes.iter().all(|b| b.is_ascii_whitespace()) {
            return Ok(Self(T::default()));
        }

        let value = serde_json::from_slice::<T>(&bytes)
            .map_err(|err| RequestError::InvalidJson(err.to_string()))?;

        Ok(Self(value))
    }
}
