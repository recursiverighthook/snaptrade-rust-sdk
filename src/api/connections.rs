//! The connections group: listing, inspecting, refreshing, syncing, disabling,
//! and deleting brokerage authorizations (connections).

use crate::auth::UserScope;
use crate::client::{Inner, encode_path_segment};
use crate::error::Result;
use crate::models::{
    BrokerageAuthorization, ConnectionAccountsResponse, DeleteConnectionConfirmation,
    DisableConfirmation, RateOfReturnResponse, RefreshConfirmation, TransactionsSyncConfirmation,
};
use crate::query::QueryBuilder;

/// Retrieve and manage user connections.
#[derive(Clone)]
pub struct ConnectionsApi {
    inner: std::sync::Arc<Inner>,
}

impl ConnectionsApi {
    pub(crate) fn new(inner: std::sync::Arc<Inner>) -> Self {
        Self { inner }
    }

    /// `GET /authorizations` — list all connections for the user.
    ///
    /// Requires a user scope under Commercial API key authentication; ignored
    /// under Personal API key or OAuth.
    pub async fn list(&self, user: &UserScope) -> Result<Vec<BrokerageAuthorization>> {
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                "/authorizations",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `GET /authorizations/{authorizationId}` — connection detail.
    pub async fn detail(&self, authorization_id: &str, user: &UserScope) -> Result<BrokerageAuthorization> {
        let path = format!("/authorizations/{}", encode_path_segment(authorization_id));
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                &path,
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `DELETE /connection/{connectionId}` — queue a connection for deletion.
    ///
    /// Asynchronous; wait for the `CONNECTION_DELETED` webhook.
    pub async fn delete(&self, connection_id: &str, user: &UserScope) -> Result<DeleteConnectionConfirmation> {
        let path = format!("/connection/{}", encode_path_segment(connection_id));
        let value = self
            .inner
            .send(
                reqwest::Method::DELETE,
                &path,
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /authorizations/{authorizationId}/refresh` — request updated
    /// data for a connection.
    ///
    /// When the connection reports `delayed` data freshness, this triggers a
    /// fresh fetch instead of serving the cache.
    pub async fn refresh(&self, authorization_id: &str, user: &UserScope) -> Result<RefreshConfirmation> {
        let path = format!("/authorizations/{}/refresh", encode_path_segment(authorization_id));
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                &path,
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /authorizations/{authorizationId}/transactions/sync` — schedule
    /// a transaction sync for a connection.
    pub async fn sync_transactions(&self, authorization_id: &str, user: &UserScope) -> Result<TransactionsSyncConfirmation> {
        let path = format!("/authorizations/{}/transactions/sync", encode_path_segment(authorization_id));
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                &path,
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /authorizations/{authorizationId}/disable` — disable a
    /// connection.
    ///
    /// A disabled connection stops fetching fresh data but keeps serving the
    /// last cached state. See
    /// <https://docs.snaptrade.com/docs/fix-broken-connections>.
    pub async fn disable(&self, authorization_id: &str, user: &UserScope) -> Result<DisableConfirmation> {
        let path = format!("/authorizations/{}/disable", encode_path_segment(authorization_id));
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                &path,
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `GET /connections/{connectionId}/accounts` — accounts under a
    /// connection.
    ///
    /// Unlike the cross-account listing on
    /// [`AccountInformationApi::list_all_user_accounts`](crate::api::AccountInformationApi::list_all_user_accounts), the data here may be
    /// real-time depending on the caller's plan.
    pub async fn list_accounts(&self, connection_id: &str, user: &UserScope) -> Result<ConnectionAccountsResponse> {
        let path = format!("/connections/{}/accounts", encode_path_segment(connection_id));
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                &path,
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `GET /authorizations/{authorizationId}/returnRates` — rate-of-return
    /// figures for a connection.
    ///
    /// `timeframes` is an optional comma-separated list of `ALL`, `1Y`, `YTD`,
    /// `1M`, `1W`, `1D` (e.g. `"ALL,1Y"`). Omit to receive all six.
    pub async fn return_rates(
        &self,
        authorization_id: &str,
        timeframes: Option<&str>,
        user: &UserScope,
    ) -> Result<RateOfReturnResponse> {
        let mut query = QueryBuilder::new();
        query.push_opt("timeframes", timeframes);
        let path = format!(
            "/authorizations/{}/returnRates",
            encode_path_segment(authorization_id)
        );
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                &path,
                query,
                None,
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }
}
