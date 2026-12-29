//! Trading request forms and responses.
//!
//! The API exposes several order-placement endpoints with deliberately
//! different request shapes (and inconsistent casing between them!). Each
//! form below mirrors exactly one endpoint's request body:
//!
//! | Endpoint | Form |
//! |---|---|
//! | `POST /trade/{tradeId}` (`Trading_placeOrder`) | [`ManualTradeForm`] |
//! | `POST /trade/place` (`Trading_placeForceOrder`) | [`ManualTradeFormWithOptions`] |
//! | `POST /trade/impact` (`Trading_getOrderImpact`) | [`ManualTradeForm`] |
//! | `POST /accounts/{id}/trading/simple` | [`SimpleTradeForm`] |
//! | `POST /accounts/{id}/trading/complex` | [`ManualTradeFormComplex`] |
//! | `POST /accounts/{id}/trading/replace` | [`ManualTradeReplaceForm`] |
//! | `POST /accounts/{id}/trading/crypto` | [`CryptoOrderForm`] |
//! | `POST /accounts/{id}/trading/options` | [`MlegTradeForm`] |
//! | `POST /accounts/{id}/trading/cancel` | [`CancelOrderRequest`] |

use serde::{Deserialize, Serialize};

use super::accounts::AccountOrderRecord;
use super::common::{
    Action, ActionWithOptions, ComplexOrderRole, ComplexOrderType, CryptoInstrumentType, MlegAction,
    MlegOrderType, MlegPriceEffect, OrderType, SimpleOrderType, SimpleTimeInForce,
    SimpleTradeAction, SimpleTradeInstrumentKind, SimpleTradeOrderType, SimpleTradePriceEffect,
    SimpleTradeTimeInForce, SimpleTradeTradingSession, TimeInForce, TimeInForceWithGtd,
    TradingInstrumentType, TradingSession,
};

// --- Instruments -------------------------------------------------------------------

/// An instrument for orders that accept equities and options
/// ([`ManualTradeFormBracket`], [`ManualTradeFormComplex`],
/// [`SimpleOrderForm`], [`CryptoOrderForm`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradingInstrument {
    /// The instrument's trading ticker symbol. For options, the 21-character
    /// OCC format, e.g. `AAPL  251114C00240000`.
    pub symbol: String,
    /// The instrument's type.
    pub r#type: TradingInstrumentType,
}

/// An instrument for crypto orders.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CryptoTradingInstrument {
    /// The instrument's trading ticker symbol, e.g. `BTC`.
    pub symbol: String,
    /// The instrument's type.
    pub r#type: CryptoInstrumentType,
}

/// An instrument for multi-leg (option) orders.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MlegTradingInstrument {
    /// The instrument's trading ticker symbol.
    pub symbol: String,
    /// The instrument's type: `OPTION` or `EQUITY`.
    pub instrument_type: MlegInstrumentType,
}

/// The instrument type for multi-leg (option) orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MlegInstrumentType {
    #[serde(rename = "OPTION")]
    Option,
    #[serde(rename = "EQUITY")]
    Equity,
}

// --- Request forms ---------------------------------------------------------------------

/// Request body for `POST /trade/{tradeId}` (`Trading_placeOrder`) and
/// `POST /trade/impact` (`Trading_getOrderImpact`).
///
/// Note the mixed-case wire values for [`order_type`](Self::order_type) and
/// [`time_in_force`](Self::time_in_force) — they match the API exactly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualTradeForm {
    /// The account to place the order in.
    pub account_id: String,
    /// `BUY` or `SELL`.
    pub action: Action,
    /// The universal symbol ID of the security to trade.
    pub universal_symbol_id: String,
    /// The order type.
    pub order_type: OrderType,
    /// The time in force.
    pub time_in_force: TimeInForce,
    /// The limit price for `Limit` and `StopLimit` orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    /// The stop price for `Stop` and `StopLimit` orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<f64>,
    /// Number of shares (equities) or contracts (options). May be fractional
    /// for eligible fractional-share orders. Must be null if
    /// [`notional_value`](Self::notional_value) is provided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<f64>,
    /// Total notional amount for the order (string or number on the wire).
    /// Must be null if [`units`](Self::units) is provided. Only certain
    /// brokerages support it; check the integrations doc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notional_value: Option<serde_json::Value>,
}

/// Request body for `POST /trade/place` (`Trading_placeForceOrder`).
///
/// Like [`ManualTradeForm`] but identifies the instrument by ticker [`symbol`](Self::symbol)
/// or [`universal_symbol_id`](Self::universal_symbol_id) (exactly one), and supports option actions,
/// trading sessions, and `GTD` time in force.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualTradeFormWithOptions {
    /// The account to place the order in.
    pub account_id: String,
    /// `BUY` / `SELL` for equities; `BUY_TO_OPEN`, `BUY_TO_CLOSE`,
    /// `SELL_TO_OPEN`, or `SELL_TO_CLOSE` for options.
    pub action: ActionWithOptions,
    /// The universal symbol ID of the security to trade. Must be null if
    /// [`symbol`](Self::symbol) is provided, otherwise required.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub universal_symbol_id: Option<String>,
    /// The security's trading ticker symbol. If provided,
    /// [`universal_symbol_id`](Self::universal_symbol_id) must be null.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    /// The order type.
    pub order_type: OrderType,
    /// The time in force. `GTD` requires
    /// [`expiry_date`](Self::expiry_date).
    pub time_in_force: TimeInForceWithGtd,
    /// The trading session, where supported. Defaults to `REGULAR`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trading_session: Option<TradingSession>,
    /// When the order expires (ISO 8601). Required when
    /// [`time_in_force`](Self::time_in_force) is `GTD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<String>,
    /// The limit price for `Limit` and `StopLimit` orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    /// The stop price for `Stop` and `StopLimit` orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<f64>,
    /// Shares (equities) or contracts (options). Must be null if
    /// [`notional_value`](Self::notional_value) is provided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<f64>,
    /// Total notional amount (string or number on the wire). Must be null if
    /// [`units`](Self::units) is provided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notional_value: Option<serde_json::Value>,
    /// Caller-supplied canonical 36-character UUID for idempotent retries.
    /// Behavior on duplicates depends on the endpoint and brokerage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_order_id: Option<String>,
}

/// A bracket order's stop-loss and take-profit configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StopLoss {
    /// The stop price, as a decimal string. Required.
    pub stop_price: String,
    /// The limit price, as a decimal string. Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_price: Option<String>,
}

/// A bracket order's take-profit configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TakeProfit {
    /// The limit price, as a decimal string.
    pub limit_price: String,
}

/// Request body for bracket orders (`Trading_placeOrder` with a bracket
/// body).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualTradeFormBracket {
    /// `BUY` / `SELL` for equities; option actions for options.
    pub action: ActionWithOptions,
    /// The instrument to trade.
    pub instrument: TradingInstrument,
    /// The order type.
    pub order_type: OrderType,
    /// The time in force.
    pub time_in_force: TimeInForce,
    /// The limit price for `Limit` and `StopLimit` orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    /// The stop price for `Stop` and `StopLimit` orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<f64>,
    /// Shares or contracts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<f64>,
    /// The stop-loss configuration.
    pub stop_loss: StopLoss,
    /// The take-profit configuration.
    pub take_profit: TakeProfit,
}

/// A single order within a complex (conditional) order group.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComplexOrderLeg {
    /// The role of this order within the complex order.
    pub order_role: ComplexOrderRole,
    /// `BUY` / `SELL` for equities; option actions for options.
    pub action: ActionWithOptions,
    /// The instrument to trade.
    pub instrument: TradingInstrument,
    /// The order type.
    pub order_type: OrderType,
    /// A positive whole number of shares or contracts.
    pub units: i64,
    /// The time in force.
    pub time_in_force: TimeInForce,
    /// The limit price. Required when [`order_type`](Self::order_type) is
    /// `Limit` or `StopLimit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    /// The stop trigger price. Required when [`order_type`](Self::order_type)
    /// is `Stop` or `StopLimit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<f64>,
}

/// Request body for placing a complex conditional order (OCO, OTO, OTOCO).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualTradeFormComplex {
    /// The complex order type.
    pub r#type: ComplexOrderType,
    /// The orders that make up the complex order. Required counts and roles
    /// per type: OCO = 2 `PEER`; OTO = 1 `TRIGGER` + 1 `CONDITIONAL`;
    /// OTOCO = 1 `TRIGGER` + 2 `PEER`.
    pub orders: Vec<ComplexOrderLeg>,
    /// Caller-supplied canonical 36-character UUID for idempotent retries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_order_id: Option<String>,
}

/// Request body for `POST /accounts/{id}/trading/replace`
/// (`Trading_replaceOrder`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualTradeReplaceForm {
    /// The brokerage order ID to replace.
    pub brokerage_order_id: String,
    /// `BUY` / `SELL` for equities; option actions for options.
    pub action: ActionWithOptions,
    /// The order type.
    pub order_type: OrderType,
    /// The time in force.
    pub time_in_force: TimeInForce,
    /// The limit price for `Limit` and `StopLimit` orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    /// The security's trading ticker symbol. Use the OCC symbol to replace an
    /// option order.
    pub symbol: String,
    /// The stop price for `Stop` and `StopLimit` orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<f64>,
    /// Shares or contracts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<f64>,
}

/// A leg of a multi-leg (option) order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MlegLeg {
    /// The leg's instrument.
    pub instrument: MlegTradingInstrument,
    /// The side of the trade.
    pub action: MlegAction,
    /// The quantity to trade: contracts for options, shares for equities.
    pub units: i64,
}

/// Request body for `POST /accounts/{id}/trading/options`
/// (`Trading_placeMlegOrder`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MlegTradeForm {
    /// Caller-supplied canonical 36-character UUID. Required for Wealthsimple
    /// orders with two or more legs; reuse it when retrying the same attempt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_order_id: Option<String>,
    /// The order type.
    pub order_type: MlegOrderType,
    /// The time in force.
    pub time_in_force: TimeInForce,
    /// The limit price, as a decimal string. Required for `LIMIT` and
    /// `STOP_LOSS_LIMIT` unless [`price_effect`](Self::price_effect) is
    /// `EVEN`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_price: Option<String>,
    /// The stop price, as a decimal string. Required for `STOP_LOSS_MARKET`
    /// and `STOP_LOSS_LIMIT`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_price: Option<String>,
    /// The desired price effect for limit orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_effect: Option<MlegPriceEffect>,
    /// The order legs. Do not mix equity and option/futures families.
    pub legs: Vec<MlegLeg>,
}

/// A leg of a simple order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimpleTradeLeg {
    /// The leg's instrument.
    pub instrument: SimpleTradeInstrument,
    /// Equities and futures require `buy` / `sell`; equity options and
    /// future options require `buy_to_open`, `buy_to_close`, `sell_to_open`,
    /// or `sell_to_close`.
    pub action: SimpleTradeAction,
    /// Positive shares or contracts for this leg, as a decimal string.
    /// Required unless the order is a single-equity market order using
    /// [`notional_value`](SimpleTradeForm::notional_value).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<String>,
}

/// An instrument in a simple order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimpleTradeInstrument {
    /// The instrument kind.
    pub kind: SimpleTradeInstrumentKind,
    /// Equity ticker, OCC equity-option symbol, or brokerage-native futures
    /// symbol. Preserve broker-specific punctuation and spacing (e.g. Tastytrade
    /// futures begin with `/`). Universal symbol IDs are not accepted.
    pub symbol: String,
}

/// Request body for `POST /accounts/{id}/trading/simple`
/// (`Trading_placeSimpleOrder`, beta).
///
/// Uses lower-case wire values, unlike [`ManualTradeForm`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimpleTradeForm {
    /// The order type.
    pub order_type: SimpleTradeOrderType,
    /// The time in force. `gtd` requires
    /// [`expiry_date`](Self::expiry_date) and a non-market single-leg
    /// equity/option order.
    pub time_in_force: SimpleTradeTimeInForce,
    /// Legs of one brokerage order. Use equity/option legs or
    /// future/future-option legs, without mixing the two families.
    pub legs: Vec<SimpleTradeLeg>,
    /// Required for `limit` and `stop_limit` orders (except multi-leg
    /// `even` price effect, which implies zero). Must be omitted or null for
    /// `market` and `stop` orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_price: Option<String>,
    /// Required for `stop` and `stop_limit` orders. Must be omitted or null
    /// for `market` and `limit` orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_price: Option<String>,
    /// Only applicable to multi-leg `limit` and `stop_limit` orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price_effect: Option<SimpleTradePriceEffect>,
    /// Caller-supplied canonical 36-character UUID. Required for Wealthsimple
    /// multi-leg placement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_order_id: Option<String>,
    /// ISO 8601 expiry timestamp, required for `gtd`. A missing timezone is
    /// treated as UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiry_date: Option<String>,
    /// Positive order value, as a decimal string. Only for single-equity
    /// market orders on eligible brokerages. Mutually exclusive with leg
    /// [`units`](SimpleTradeLeg::units).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notional_value: Option<String>,
    /// `regular` (default) or `extended` session for eligible US equities.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trading_session: Option<SimpleTradeTradingSession>,
}

/// Request body for `POST /accounts/{id}/trading/crypto` and the simple
/// crypto order endpoint (`Trading_placeCryptoOrder`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CryptoOrderForm {
    /// The instrument to trade.
    pub instrument: CryptoTradingInstrument,
    /// `BUY` or `SELL`.
    pub side: Action,
    /// The order type.
    pub r#type: SimpleOrderType,
    /// The time in force.
    pub time_in_force: SimpleTimeInForce,
    /// The amount of the base currency to buy or sell, as a decimal string.
    pub amount: String,
    /// Required for `LIMIT`, `STOP_LOSS_LIMIT`, and `TAKE_PROFIT_LIMIT`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_price: Option<String>,
    /// Required for `STOP_LOSS_MARKET`, `STOP_LOSS_LIMIT`, and
    /// `TAKE_PROFIT_MARKET`, `TAKE_PROFIT_LIMIT`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_price: Option<String>,
    /// Valid and required only for `LIMIT` orders: rejects orders that would
    /// fill immediately, to avoid TAKER fees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post_only: Option<bool>,
    /// Required when [`time_in_force`](Self::time_in_force) is `GTD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiration_date: Option<String>,
}

/// Request body for `POST /accounts/{id}/trading/simple`'s sibling
/// `SimpleOrderForm` shape (`Trading_placeSimpleOrder` legacy alias and
/// `Trading_previewCryptoOrder`-adjacent endpoints use
/// [`CryptoOrderForm`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimpleOrderForm {
    /// The instrument to trade.
    pub instrument: TradingInstrument,
    /// `BUY` or `SELL`.
    pub side: Action,
    /// The order type.
    pub r#type: SimpleOrderType,
    /// The time in force.
    pub time_in_force: SimpleTimeInForce,
    /// The amount of the base currency to buy or sell, as a decimal string.
    pub amount: String,
    /// Required for `LIMIT`, `STOP_LOSS_LIMIT`, and `TAKE_PROFIT_LIMIT`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_price: Option<String>,
    /// Required for `STOP_LOSS_MARKET`, `STOP_LOSS_LIMIT`,
    /// `TAKE_PROFIT_MARKET`, and `TAKE_PROFIT_LIMIT`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_price: Option<String>,
    /// Valid and required only for `LIMIT` orders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post_only: Option<bool>,
    /// Required when [`time_in_force`](Self::time_in_force) is `GTD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiration_date: Option<String>,
}

/// Request body for `POST /accounts/{id}/trading/cancel`
/// (`Trading_cancelOrder`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CancelOrderRequest {
    /// The brokerage order ID to cancel.
    #[serde(rename = "brokerage_order_id")]
    pub brokerage_order_id: String,
}

/// Request body for the order-detail endpoint
/// (`AccountInformation_getUserAccountOrderDetail`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderDetailRequest {
    /// The brokerage order ID to look up.
    #[serde(rename = "brokerage_order_id")]
    pub brokerage_order_id: String,
}

/// Request body for trade-detection subscription creation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradeDetectionSubscriptionRequest {
    /// The account to watch for new trades.
    pub account_id: String,
    /// How often the subscribed account should be checked for new trades, in
    /// seconds. Must match an active Trade Detection plan.
    pub check_interval_seconds: i64,
}

/// Request body for trade-detection subscription cancellation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradeDetectionCancelRequest {
    /// The account whose subscription should be cancelled.
    pub account_id: String,
}

/// Optional body for validated-trade endpoints.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ValidatedTradeBody {
    /// Defaults to true. When false, latency is reduced but returned orders
    /// are more likely to be of status `PENDING`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_to_confirm: Option<bool>,
}

// --- Responses ---------------------------------------------------------------------------

/// Response of `Trading_placeSimpleOrder`: the brokerage order ID plus a
/// submission-time snapshot when all legs can be represented.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimpleTradeResponse {
    /// The brokerage order ID (or Robinhood approval ID).
    pub brokerage_order_id: String,
    /// Submission-time snapshot, included when all legs can be represented.
    #[serde(default)]
    pub order: Option<super::accounts::AccountOrder>,
}

/// Response of `Trading_cancelOrder`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CancelOrderResponse {
    /// The cancelled brokerage order ID.
    pub brokerage_order_id: String,
    /// The raw response from the brokerage, if any.
    #[serde(default)]
    pub raw_response: Option<serde_json::Value>,
}

/// Response of order-update endpoints (`Trading_replaceOrder`,
/// `Trading_placeOrder`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderUpdatedResponse {
    /// The brokerage order ID.
    pub brokerage_order_id: String,
    /// The updated order record, if the brokerage returned one.
    #[serde(default)]
    pub order: Option<AccountOrderRecord>,
}

/// Response of `Trading_placeMlegOrder`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MlegOrderResponse {
    /// The brokerage order ID.
    pub brokerage_order_id: String,
    /// The order records for the placed legs.
    pub orders: Vec<AccountOrderRecord>,
}

/// Response of complex-order placement. AccountOrderRecord rows for the legs
/// are hydrated by the next brokerage sync; query them later using
/// [`brokerage_group_order_id`](Self::brokerage_group_order_id).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComplexOrderResponse {
    /// The complex order type that was placed.
    pub r#type: ComplexOrderType,
    /// The brokerage-assigned identifier linking all legs of this complex
    /// order. May be null when the brokerage does not return one.
    #[serde(default)]
    pub brokerage_group_order_id: Option<String>,
}

/// A submitted manual order, as echoed by the API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualTrade {
    /// The trade ID.
    #[serde(default)]
    pub id: Option<String>,
    /// The account the order was placed in.
    #[serde(default)]
    pub account: Option<String>,
    /// The order type.
    #[serde(default)]
    pub order_type: Option<String>,
    /// The time in force.
    #[serde(default)]
    pub time_in_force: Option<String>,
    /// The traded symbol information.
    #[serde(default)]
    pub symbol: Option<ManualTradeSymbol>,
    /// The side of the trade.
    #[serde(default)]
    pub action: Option<String>,
    /// Shares or contracts.
    #[serde(default)]
    pub units: Option<f64>,
    /// The trade price.
    #[serde(default)]
    pub price: Option<f64>,
}

/// Symbol information echoed on a manual trade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualTradeSymbol {
    /// The universal symbol ID.
    #[serde(default)]
    pub universal_symbol_id: Option<String>,
    /// The currency.
    #[serde(default)]
    pub currency: Option<serde_json::Value>,
    /// Deprecated.
    #[serde(default)]
    pub local_id: Option<String>,
    /// Deprecated.
    #[serde(default)]
    pub symbol: Option<String>,
    /// The brokerage symbol ID.
    #[serde(default)]
    pub brokerage_symbol_id: Option<String>,
}

/// The estimated impact of a manual order on the account balance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualTradeImpact {
    /// The account the order would be placed in.
    #[serde(default)]
    pub account: Option<String>,
    /// The currency ID (UUID).
    #[serde(default)]
    pub currency: Option<String>,
    /// Remaining cash after the order.
    #[serde(default)]
    pub remaining_cash: Option<f64>,
    /// Estimated commission.
    #[serde(default)]
    pub estimated_commission: Option<f64>,
    /// Forex fees.
    #[serde(default)]
    pub forex_fees: Option<f64>,
}

/// A balance snapshot accompanying an impact estimate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualTradeBalance {
    /// The account.
    #[serde(default)]
    pub account: Option<super::accounts::AccountSimple>,
    /// The currency.
    #[serde(default)]
    pub currency: Option<serde_json::Value>,
    /// Cash after the order.
    #[serde(default)]
    pub cash: Option<f64>,
}

/// Response of `Trading_getOrderImpact`: the trade, its impact, and the
/// combined remaining balance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManualTradeAndImpact {
    /// The trade that was evaluated.
    #[serde(default)]
    pub trade: Option<ManualTrade>,
    /// The impact estimates.
    #[serde(default)]
    pub trade_impacts: Vec<ManualTradeImpact>,
    /// The combined remaining balance.
    #[serde(default)]
    pub combined_remaining_balance: Option<ManualTradeBalance>,
}

/// Estimated cash change and fees for an option order before it is placed
/// (`Trading_getOptionImpact`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionImpact {
    /// Estimated cash change for the order, before fees, as a decimal string.
    #[serde(default)]
    pub estimated_cash_change: Option<String>,
    /// Direction of the cash change: `CREDIT`, `DEBIT`, `EVEN`, or `UNKNOWN`.
    #[serde(default)]
    pub cash_change_direction: Option<String>,
    /// Estimated total transaction fees and commissions, as a decimal string.
    #[serde(default)]
    pub estimated_fee_total: Option<String>,
}

/// A cryptocurrency pair quote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CryptocurrencyPairQuote {
    /// The highest price a buyer is willing to pay, as a decimal string.
    pub bid: String,
    /// The lowest price a seller is willing to accept, as a decimal string.
    pub ask: String,
    /// The midpoint, as a decimal string.
    #[serde(default)]
    pub mid: Option<String>,
    /// The quote timestamp (ISO 8601).
    #[serde(default)]
    pub timestamp: Option<String>,
}

/// The estimated fee for a crypto order preview.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CryptoFee {
    /// The fee currency.
    pub currency: String,
    /// The fee amount, as a decimal string.
    pub amount: String,
}

/// Response of `Trading_previewCryptoOrder`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CryptoOrderPreview {
    /// The estimated fee, if the brokerage provides one.
    #[serde(default)]
    pub estimated_fee: Option<CryptoFee>,
}

/// A quote for one symbol (`Trading_getUserAccountQuotes` legacy shape).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SymbolQuote {
    /// The quoted symbol (universal symbol shape).
    #[serde(default)]
    pub symbol: Option<serde_json::Value>,
    /// The last trade price.
    #[serde(default)]
    pub last_trade_price: Option<f64>,
    /// The bid price.
    #[serde(default)]
    pub bid_price: Option<f64>,
    /// The ask price.
    #[serde(default)]
    pub ask_price: Option<f64>,
    /// The bid size.
    #[serde(default)]
    pub bid_size: Option<f64>,
    /// The ask size.
    #[serde(default)]
    pub ask_size: Option<f64>,
}

/// Quotes for the requested symbols.
pub type SymbolsQuotes = Vec<SymbolQuote>;

/// An option quote (`Trading_getUserAccountOptionQuotes`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionQuote {
    /// The quoted option's ticker.
    #[serde(default)]
    pub symbol: Option<String>,
    /// The synthetic (implied) price of the option.
    #[serde(default)]
    pub synthetic_price: Option<f64>,
    /// The implied volatility.
    #[serde(default)]
    pub implied_volatility: Option<f64>,
    /// The quote timestamp (ISO 8601).
    #[serde(default)]
    pub timestamp: Option<String>,
    /// The option Greeks, if provided by the brokerage.
    #[serde(default)]
    pub greeks: Option<serde_json::Value>,
}

/// A searchable cryptocurrency pair instrument.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CryptocurrencyPair {
    /// The pair symbol, e.g. `BTC-USD`.
    #[serde(default)]
    pub symbol: Option<String>,
    /// The base currency symbol.
    #[serde(default)]
    pub base: Option<String>,
    /// The quote currency symbol.
    #[serde(default)]
    pub quote: Option<String>,
}

/// A page of searchable cryptocurrency pair instruments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CryptocurrencyPairSearchResponse {
    /// The matching instruments.
    pub items: Vec<CryptocurrencyPair>,
}