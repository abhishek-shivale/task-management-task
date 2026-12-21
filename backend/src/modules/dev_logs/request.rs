use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Default, Deserialize, IntoParams)]
pub struct DevEmailLogQuery {
    /// Optional recipient email filter (case-insensitive).
    #[param(example = "jamesbond@example.com")]
    pub email: Option<String>,
}
