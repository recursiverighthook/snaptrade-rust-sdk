//! Connection (brokerage authorization) types.
//!
//! "Connection" and "brokerage authorization" are interchangeable; a
//! connection is usually tied to a single login at a brokerage and can contain
//! multiple brokerage accounts.

use serde::{Deserialize, Serialize};


/// A single connection with a brokerage.
///
/// SnapTrade de-duplicates connections per user: connecting the same brokerage
/// with the same credentials returns the existing connection instead of
/// creating a new one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrokerageAuthorization {
    /// The connection ID (UUID). Also called the brokerage authorization ID.
    #[serde(default)]
    pub id: Option<String>,
    /// Timestamp of when the connection was established in SnapTrade (ISO
    /// 8601).
    #[serde(default)]
    pub created_date: Option<String>,
    /// The brokerage this connection belongs to.
    #[serde(default)]
    pub brokerage: Option<super::reference_data::Brokerage>,
    /// A short, human-readable name for the connection.
    #[serde(default)]
    pub name: Option<String>,
    /// Whether the connection is read-only (`read`) or trade-enabled
    /// (`trade`).
    #[serde(default)]
    pub r#type: Option<String>,
    /// Whether the connection is disabled. A disabled connection can no
    /// longer access the latest data from the brokerage but continues to
    /// return the last cached state. See
    /// <https://docs.snaptrade.com/docs/fix-broken-connections>.
    #[serde(default)]
    pub disabled: Option<bool>,
    /// Timestamp of when the connection was disabled (ISO 8601), if disabled.
    #[serde(default)]
    pub disabled_date: Option<String>,
    /// Deprecated. Additional data about the connection; specific to the
    /// brokerage with no standard format.
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
    /// Deprecated. Timestamp of when the connection was last updated.
    #[serde(default)]
    pub updated_date: Option<String>,
    /// Whether the connection is eligible for a payout. Experimental; not
    /// generally available for all partners.
    #[serde(default)]
    pub is_eligible_for_payout: Option<bool>,
    /// Data freshness provided by the institution and by SnapTrade. The
    /// connection's data is effectively delayed if either value is `delayed`.
    #[serde(default)]
    pub data_freshness_mode: Option<DataFreshnessMode>,
}

/// The data freshness provided by the institution and by SnapTrade for a
/// connection. The two values are independent; the connection's data is
/// effectively delayed if either value is `delayed`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataFreshnessMode {
    /// `realtime` means the institution provides current data; `delayed` means
    /// the institution itself does not allow intra-day data updates.
    pub institution: String,
    /// `realtime` means SnapTrade retrieves current data during API calls;
    /// `delayed` means SnapTrade serves cached data (daily plan, or too
    /// latency-intensive to fetch live). When `delayed`, use the manual
    /// refresh endpoint to request updated data.
    pub snaptrade: String,
}

/// Confirmation that a connection refresh was scheduled.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RefreshConfirmation {
    /// Human-friendly confirmation detail.
    #[serde(default)]
    pub detail: Option<String>,
}

/// Confirmation that transaction syncs were scheduled.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransactionsSyncConfirmation {
    /// Human-friendly confirmation detail.
    #[serde(default)]
    pub detail: Option<String>,
}

/// Confirmation that a connection was queued for deletion. Deletion is
/// asynchronous; wait for the `CONNECTION_DELETED` webhook.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeleteConnectionConfirmation {
    /// Human-friendly confirmation detail.
    #[serde(default)]
    pub detail: Option<String>,
    /// The ID of the connection scheduled for deletion.
    #[serde(default)]
    pub connection_id: Option<String>,
}

/// Confirmation that a connection was disabled.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisableConfirmation {
    /// Human-friendly confirmation detail.
    #[serde(default)]
    pub detail: Option<String>,
}

/// Accounts under a connection or across all of a user's connections.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConnectionAccountsResponse {
    /// Accounts returned for the request.
    pub results: Vec<super::accounts::ConnectionAccount>,
}

/// Rate-of-return figures for a connection or account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RateOfReturnResponse {
    /// Return percentages per timeframe, directly from the brokerage.
    #[serde(default)]
    pub data: Vec<RateOfReturnObject>,
}

/// A single rate-of-return figure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RateOfReturnObject {
    /// The timeframe this return reflects.
    #[serde(default)]
    pub timeframe: Option<String>,
    /// The percent return (e.g. `5.97` means 5.97%).
    #[serde(default)]
    pub return_percent: Option<f64>,
    /// The date this was fetched (ISO 8601).
    #[serde(default)]
    pub created_date: Option<String>,
}