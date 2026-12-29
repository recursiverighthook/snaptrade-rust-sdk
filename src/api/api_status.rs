//! The API-status group (`ApiStatus_check`).


use crate::client::Inner;
use crate::error::Result;
use crate::models::Status;
use crate::query::QueryBuilder;

/// Check whether the API is operational.
#[derive(Clone)]
pub struct ApiStatusApi {
    inner: std::sync::Arc<Inner>,
}

impl ApiStatusApi {
    pub(crate) fn new(inner: std::sync::Arc<Inner>) -> Self {
        Self { inner }
    }

    /// `GET /` — the API status document.
    ///
    /// Requires no authentication, but the client still needs an auth mode so
    /// it knows its base URL.
    pub async fn check(&self) -> Result<Status> {
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                "/",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }
}
