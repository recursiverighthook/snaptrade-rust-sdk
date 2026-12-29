//! The trading group: placing, cancelling, and replacing orders.
//!
//! All endpoints here are user-scoped under Commercial API key authentication;
//! the [`UserScope`] is ignored under Personal API key or OAuth.

use crate::auth::UserScope;
use crate::client::{Inner, encode_path_segment};
use crate::error::Result;
use crate::models::{
    AccountOrderRecord, CancelOrderRequest, CancelOrderResponse, ComplexOrderResponse,
    ManualTradeAndImpact, ManualTradeForm, ManualTradeFormComplex,
    ManualTradeFormWithOptions, ManualTradeReplaceForm, MlegOrderResponse, MlegTradeForm,
    SimpleTradeForm, SimpleTradeResponse,
};
use crate::query::QueryBuilder;

/// Manage orders on user accounts.
#[derive(Clone)]
pub struct TradingApi {
    inner: std::sync::Arc<Inner>,
}

impl TradingApi {
    pub(crate) fn new(inner: std::sync::Arc<Inner>) -> Self {
        Self { inner }
    }

    /// `POST /trade/{tradeId}` (`Trading_placeOrder`) — place an equity order.
    ///
    /// The `tradeId` path parameter is accepted by the API but ignored; the
    /// order is identified by the request body's `account_id` and symbol.
    pub async fn place_order(&self, trade_id: &str, form: &ManualTradeForm, user: &UserScope) -> Result<AccountOrderRecord> {
        let path = format!("/trade/{}", encode_path_segment(trade_id));
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                &path,
                QueryBuilder::new(),
                Some(&serde_json::to_value(form).unwrap_or_default()),
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /trade/place` (`Trading_placeForceOrder`) — place an order,
    /// identifying the instrument by ticker or universal symbol ID.
    pub async fn place_force_order(&self, form: &ManualTradeFormWithOptions, user: &UserScope) -> Result<AccountOrderRecord> {
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                "/trade/place",
                QueryBuilder::new(),
                Some(&serde_json::to_value(form).unwrap_or_default()),
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /trade/impact` — estimate an order's impact on the account
    /// balance before placing it.
    pub async fn get_order_impact(&self, form: &ManualTradeForm, user: &UserScope) -> Result<ManualTradeAndImpact> {
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                "/trade/impact",
                QueryBuilder::new(),
                Some(&serde_json::to_value(form).unwrap_or_default()),
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /accounts/{accountId}/trading/simple` (`Trading_placeSimpleOrder`,
    /// beta) — place an order using the lower-cased simple-order wire format.
    pub async fn place_simple_order(&self, account_id: &str, form: &SimpleTradeForm, user: &UserScope) -> Result<SimpleTradeResponse> {
        let path = format!("/accounts/{}/trading/simple", encode_path_segment(account_id));
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                &path,
                QueryBuilder::new(),
                Some(&serde_json::to_value(form).unwrap_or_default()),
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /accounts/{accountId}/trading/complex` — place a complex
    /// conditional order (OCO, OTO, OTOCO).
    pub async fn place_complex_order(&self, account_id: &str, form: &ManualTradeFormComplex, user: &UserScope) -> Result<ComplexOrderResponse> {
        let path = format!("/accounts/{}/trading/complex", encode_path_segment(account_id));
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                &path,
                QueryBuilder::new(),
                Some(&serde_json::to_value(form).unwrap_or_default()),
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /accounts/{accountId}/trading/options` (`Trading_placeMlegOrder`)
    /// — place a multi-leg (option) order.
    pub async fn place_mleg_order(&self, account_id: &str, form: &MlegTradeForm, user: &UserScope) -> Result<MlegOrderResponse> {
        let path = format!("/accounts/{}/trading/options", encode_path_segment(account_id));
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                &path,
                QueryBuilder::new(),
                Some(&serde_json::to_value(form).unwrap_or_default()),
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /accounts/{accountId}/trading/crypto` — place a crypto order.
    pub async fn place_crypto_order(&self, account_id: &str, form: &crate::models::CryptoOrderForm, user: &UserScope) -> Result<AccountOrderRecord> {
        let path = format!("/accounts/{}/trading/crypto", encode_path_segment(account_id));
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                &path,
                QueryBuilder::new(),
                Some(&serde_json::to_value(form).unwrap_or_default()),
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /accounts/{accountId}/trading/replace` — replace an existing
    /// pending order.
    ///
    /// Brokerage-dependent: the brokerage order ID may or may not change.
    pub async fn replace_order(&self, account_id: &str, form: &ManualTradeReplaceForm, user: &UserScope) -> Result<AccountOrderRecord> {
        let path = format!("/accounts/{}/trading/replace", encode_path_segment(account_id));
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                &path,
                QueryBuilder::new(),
                Some(&serde_json::to_value(form).unwrap_or_default()),
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /accounts/{accountId}/trading/cancel` — cancel an order.
    pub async fn cancel_order(&self, account_id: &str, request: &CancelOrderRequest, user: &UserScope) -> Result<CancelOrderResponse> {
        let path = format!("/accounts/{}/trading/cancel", encode_path_segment(account_id));
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                &path,
                QueryBuilder::new(),
                Some(&serde_json::to_value(request).unwrap_or_default()),
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }
}
