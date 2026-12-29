//! Usage-management types.

use serde::{Deserialize, Serialize};

/// Aggregate usage statistics for the calling partner (`GET /management/stats`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConnectedAssetPartnerStats {
    /// Total registered users.
    pub total_users: i64,
    /// Users with at least one active connection.
    pub total_connected_users: i64,
    /// Total active connections.
    pub total_active_connections: i64,
    /// Total disabled connections.
    pub total_disabled_connections: i64,
    /// Users authenticated via OAuth, when applicable.
    #[serde(default)]
    pub oauth_total_users: Option<i64>,
    /// Connected users via OAuth, when applicable.
    #[serde(default)]
    pub oauth_total_connected_users: Option<i64>,
    /// Active connections via OAuth, when applicable.
    #[serde(default)]
    pub oauth_total_active_connections: Option<i64>,
    /// Disabled connections via OAuth, when applicable.
    #[serde(default)]
    pub oauth_total_disabled_connections: Option<i64>,
    /// Total value of connected assets.
    #[serde(default)]
    pub connected_assets: Option<f64>,
    /// Total value of assets on disabled connections.
    #[serde(default)]
    pub disabled_connected_assets: Option<f64>,
    /// Connected asset value via OAuth.
    #[serde(default)]
    pub oauth_connected_assets: Option<f64>,
    /// Disabled connected asset value via OAuth.
    #[serde(default)]
    pub oauth_disabled_connected_assets: Option<f64>,
    /// The currency [`connected_assets`](Self::connected_assets) is denominated in.
    pub connected_assets_currency: String,
    /// When the connected-asset figure was calculated (ISO 8601).
    #[serde(default)]
    pub connected_assets_calculated_at: Option<String>,
}

/// Aggregate usage statistics for the calling partner (legacy `GET /snapTrade/stats`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartnerStats {
    /// Total registered users.
    pub total_users: i64,
    /// Users with at least one active connection.
    pub total_connected_users: i64,
    /// Total active connections.
    pub total_active_connections: i64,
    /// Total disabled connections.
    pub total_disabled_connections: i64,
    /// Users authenticated via OAuth, when applicable.
    #[serde(default)]
    pub oauth_total_users: Option<i64>,
    /// Connected users via OAuth, when applicable.
    #[serde(default)]
    pub oauth_total_connected_users: Option<i64>,
    /// Active connections via OAuth, when applicable.
    #[serde(default)]
    pub oauth_total_active_connections: Option<i64>,
    /// Disabled connections via OAuth, when applicable.
    #[serde(default)]
    pub oauth_total_disabled_connections: Option<i64>,
    /// Assets under management.
    #[serde(default)]
    pub assets_under_management: Option<f64>,
    /// Assets under management on disabled connections.
    #[serde(default)]
    pub disabled_assets_under_management: Option<f64>,
    /// AUM via OAuth.
    #[serde(default)]
    pub oauth_assets_under_management: Option<f64>,
    /// Disabled AUM via OAuth.
    #[serde(default)]
    pub oauth_disabled_assets_under_management: Option<f64>,
    /// The currency [`assets_under_management`](Self::assets_under_management)
    /// is denominated in.
    pub assets_under_management_currency: String,
    /// When the AUM figure was calculated (ISO 8601).
    #[serde(default)]
    pub assets_under_management_calculated_at: Option<String>,
}

/// An active Trade Detection subscription.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradeDetectionSubscription {
    /// The subscribed account.
    #[serde(rename = "accountId")]
    pub account_id: String,
    /// The cost of the subscription, as a decimal string.
    pub cost: String,
    /// How often the account is checked for new trades, in seconds.
    pub check_interval_seconds: i64,
}

/// Confirmation that a Trade Detection subscription was cancelled.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradeDetectionCancelSubscriptionResponse {
    /// Whether the subscription was (already) cancelled.
    pub success: bool,
}
