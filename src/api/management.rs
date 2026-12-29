//! The management group: usage statistics and Trade Detection subscriptions.

use crate::auth::UserScope;
use crate::client::Inner;
use crate::error::Result;
use crate::models::{
    ConnectedAssetPartnerStats, PartnerStats, TradeDetectionCancelSubscriptionResponse,
    TradeDetectionSubscription,
};
use crate::query::QueryBuilder;

/// Usage statistics and Trade Detection subscriptions.
#[derive(Clone)]
pub struct ManagementApi {
    inner: std::sync::Arc<Inner>,
}

impl ManagementApi {
    pub(crate) fn new(inner: std::sync::Arc<Inner>) -> Self {
        Self { inner }
    }

    /// `GET /management/stats` — usage statistics for your Client ID.
    pub async fn get_stats(&self) -> Result<ConnectedAssetPartnerStats> {
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                "/management/stats",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `GET /snapTrade/stats` — usage statistics (legacy shape).
    pub async fn get_stats_legacy(&self) -> Result<PartnerStats> {
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                "/snapTrade/stats",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `GET /snapTrade/tradeDetection/subscriptions` — active Trade Detection
    /// subscriptions.
    ///
    /// Requires a user scope under Commercial API key authentication.
    pub async fn list_trade_detection_subscriptions(&self, user: &UserScope) -> Result<Vec<TradeDetectionSubscription>> {
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                "/snapTrade/tradeDetection/subscriptions",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /snapTrade/tradeDetection/subscriptions` — subscribe an account
    /// to Trade Detection.
    ///
    /// Requires a user scope under Commercial API key authentication.
    pub async fn add_trade_detection_subscription(
        &self,
        request: &crate::models::TradeDetectionSubscriptionRequest,
        user: &UserScope,
    ) -> Result<TradeDetectionSubscription> {
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                "/snapTrade/tradeDetection/subscriptions",
                QueryBuilder::new(),
                Some(&serde_json::to_value(request).unwrap_or_default()),
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /snapTrade/tradeDetection/subscriptions/cancel` — cancel a
    /// Trade Detection subscription.
    ///
    /// The spec's security block for this endpoint does not include user
    /// credentials; the account is identified by the request body.
    pub async fn cancel_trade_detection_subscription(
        &self,
        request: &crate::models::TradeDetectionCancelRequest,
    ) -> Result<TradeDetectionCancelSubscriptionResponse> {
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                "/snapTrade/tradeDetection/subscriptions/cancel",
                QueryBuilder::new(),
                Some(&serde_json::to_value(request).unwrap_or_default()),
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }
}
