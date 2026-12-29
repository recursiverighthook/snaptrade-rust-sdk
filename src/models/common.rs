//! Types shared across API groups.

use serde::{Deserialize, Serialize};

/// A monetary amount with its ISO-4217 currency, as reported by the API for
/// net values, balances, and similar fields.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MoneyAmount {
    /// The amount, denominated in [`currency`](Self::currency).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// The ISO-4217 currency code (e.g. `USD`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

/// Pagination metadata returned by list endpoints that support it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaginationDetails {
    /// The starting point of the paginated results.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// The maximum number of items returned per page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// The total number of items available across all pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
}

/// The side of a trade, for forms that accept only `BUY` / `SELL`
/// (`ManualTradeForm`, `SimpleOrderForm`, `CryptoOrderForm`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    #[serde(rename = "BUY")]
    Buy,
    #[serde(rename = "SELL")]
    Sell,
}

/// The side of a trade, for forms that also accept option actions
/// (`ManualTradeFormWithOptions`, `ManualTradeFormBracket`,
/// `ManualTradeReplaceForm`, complex-order legs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionWithOptions {
    #[serde(rename = "BUY")]
    Buy,
    #[serde(rename = "SELL")]
    Sell,
    #[serde(rename = "BUY_TO_OPEN")]
    BuyToOpen,
    #[serde(rename = "BUY_TO_CLOSE")]
    BuyToClose,
    #[serde(rename = "SELL_TO_OPEN")]
    SellToOpen,
    #[serde(rename = "SELL_TO_CLOSE")]
    SellToClose,
}

/// Order type for the manual trade form (`ManualTradeForm`,
/// `ManualTradeFormWithOptions`, `ManualTradeFormBracket`,
/// `ManualTradeFormComplex`, `ManualTradeReplaceForm`). Note the mixed-case
/// wire values — they match the API exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderType {
    #[serde(rename = "Limit")]
    Limit,
    #[serde(rename = "Market")]
    Market,
    #[serde(rename = "StopLimit")]
    StopLimit,
    #[serde(rename = "Stop")]
    Stop,
}

/// Time in force for the manual trade form (no `GTD`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeInForce {
    #[serde(rename = "FOK")]
    Fok,
    #[serde(rename = "Day")]
    Day,
    #[serde(rename = "GTC")]
    Gtc,
    #[serde(rename = "IOC")]
    Ioc,
}

/// Time in force for `ManualTradeFormWithOptions`, which additionally
/// supports `GTD` (good-til-date, requires `expiry_date`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeInForceWithGtd {
    #[serde(rename = "FOK")]
    Fok,
    #[serde(rename = "Day")]
    Day,
    #[serde(rename = "GTC")]
    Gtc,
    #[serde(rename = "IOC")]
    Ioc,
    #[serde(rename = "GTD")]
    Gtd,
}

/// Trading session for orders that support extended hours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TradingSession {
    #[default]
    #[serde(rename = "REGULAR")]
    Regular,
    #[serde(rename = "EXTENDED")]
    Extended,
}

/// Order type for crypto and simple order forms (upper-case wire values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimpleOrderType {
    #[serde(rename = "MARKET")]
    Market,
    #[serde(rename = "LIMIT")]
    Limit,
    #[serde(rename = "STOP_LOSS_MARKET")]
    StopLossMarket,
    #[serde(rename = "STOP_LOSS_LIMIT")]
    StopLossLimit,
    #[serde(rename = "TAKE_PROFIT_MARKET")]
    TakeProfitMarket,
    #[serde(rename = "TAKE_PROFIT_LIMIT")]
    TakeProfitLimit,
}

/// Time in force for crypto and simple order forms (upper-case wire values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimpleTimeInForce {
    #[serde(rename = "GTC")]
    Gtc,
    #[serde(rename = "FOK")]
    Fok,
    #[serde(rename = "IOC")]
    Ioc,
    #[serde(rename = "GTD")]
    Gtd,
}

/// Order type for multi-leg (option) orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MlegOrderType {
    #[serde(rename = "MARKET")]
    Market,
    #[serde(rename = "LIMIT")]
    Limit,
    #[serde(rename = "STOP_LOSS_MARKET")]
    StopLossMarket,
    #[serde(rename = "STOP_LOSS_LIMIT")]
    StopLossLimit,
}

/// Side of a trade for multi-leg (option) orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MlegAction {
    #[serde(rename = "BUY")]
    Buy,
    #[serde(rename = "SELL")]
    Sell,
    #[serde(rename = "BUY_TO_OPEN")]
    BuyToOpen,
    #[serde(rename = "BUY_TO_CLOSE")]
    BuyToClose,
    #[serde(rename = "SELL_TO_OPEN")]
    SellToOpen,
    #[serde(rename = "SELL_TO_CLOSE")]
    SellToClose,
}

/// Price effect for multi-leg limit orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MlegPriceEffect {
    #[serde(rename = "CREDIT")]
    Credit,
    #[serde(rename = "DEBIT")]
    Debit,
    #[serde(rename = "EVEN")]
    Even,
}

/// The kind of complex (conditional) order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComplexOrderType {
    /// One Cancels the Other — two peer orders.
    #[serde(rename = "OCO")]
    Oco,
    /// One Triggers the Other — a trigger order and a conditional order.
    #[serde(rename = "OTO")]
    Oto,
    /// One Triggers a One Cancels the Other — a trigger order and two peers.
    #[serde(rename = "OTOCO")]
    OtocO,
}

/// The role of an order within a complex order group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComplexOrderRole {
    #[serde(rename = "TRIGGER")]
    Trigger,
    #[serde(rename = "CONDITIONAL")]
    Conditional,
    #[serde(rename = "PEER")]
    Peer,
}

/// Instrument type for crypto order forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CryptoInstrumentType {
    #[serde(rename = "CRYPTOCURRENCY")]
    Cryptocurrency,
    #[serde(rename = "CRYPTOCURRENCY_PAIR")]
    CryptocurrencyPair,
}

/// Instrument type for trading instruments (simple/complex order forms).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradingInstrumentType {
    #[serde(rename = "EQUITY")]
    Equity,
    #[serde(rename = "OPTION")]
    Option,
    #[serde(rename = "CRYPTOCURRENCY")]
    Cryptocurrency,
    #[serde(rename = "CRYPTOCURRENCY_PAIR")]
    CryptocurrencyPair,
}

/// Instrument kind for the simple trade form (`/trading/simple`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimpleTradeInstrumentKind {
    #[serde(rename = "equity")]
    Equity,
    #[serde(rename = "option")]
    Option,
    #[serde(rename = "future")]
    Future,
    #[serde(rename = "future_option")]
    FutureOption,
}

/// Order type for the simple trade form (lower-case wire values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimpleTradeOrderType {
    #[serde(rename = "limit")]
    Limit,
    #[serde(rename = "market")]
    Market,
    #[serde(rename = "stop")]
    Stop,
    #[serde(rename = "stop_limit")]
    StopLimit,
}

/// Time in force for the simple trade form (lower-case wire values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimpleTradeTimeInForce {
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "gtc")]
    Gtc,
    #[serde(rename = "gtd")]
    Gtd,
    #[serde(rename = "fok")]
    Fok,
    #[serde(rename = "ioc")]
    Ioc,
}

/// Side of a trade for the simple trade form (lower-case wire values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimpleTradeAction {
    #[serde(rename = "buy")]
    Buy,
    #[serde(rename = "sell")]
    Sell,
    #[serde(rename = "buy_to_open")]
    BuyToOpen,
    #[serde(rename = "buy_to_close")]
    BuyToClose,
    #[serde(rename = "sell_to_open")]
    SellToOpen,
    #[serde(rename = "sell_to_close")]
    SellToClose,
}

/// Price effect for the simple trade form (lower-case wire values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SimpleTradePriceEffect {
    #[serde(rename = "credit")]
    Credit,
    #[serde(rename = "debit")]
    Debit,
    #[serde(rename = "even")]
    Even,
}

/// Trading session for the simple trade form (lower-case wire values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SimpleTradeTradingSession {
    #[default]
    #[serde(rename = "regular")]
    Regular,
    #[serde(rename = "extended")]
    Extended,
}

/// The connection type requested when generating a Connection Portal URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ConnectionType {
    /// Data access only.
    #[default]
    #[serde(rename = "read")]
    Read,
    /// Data and trading access.
    #[serde(rename = "trade")]
    Trade,
    /// Attempts a trading connection if the brokerage supports it, otherwise
    /// falls back to read-only access automatically.
    #[serde(rename = "trade-if-available")]
    TradeIfAvailable,
}

/// Whether a connection is read-only or trade-enabled, as reported on a
/// [`BrokerageAuthorization`](crate::models::connections::BrokerageAuthorization).
pub type ConnectionTypeFlag = String;

/// The timeframe of a rate-of-return figure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReturnRateTimeframe {
    #[serde(rename = "ALL")]
    All,
    #[serde(rename = "1Y")]
    OneYear,
    #[serde(rename = "YTD")]
    Ytd,
    #[serde(rename = "1M")]
    OneMonth,
    #[serde(rename = "1W")]
    OneWeek,
    #[serde(rename = "1D")]
    OneDay,
}

/// The account category, normalized across institutions.
///
/// Returned (as a plain string) on account listing responses; use it to filter
/// out non-investment accounts. See
/// <https://docs.snaptrade.com/docs/filtering-accounts-by-category>.
pub type AccountCategory = String;

/// The API status document (`GET /`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Status {
    /// The API version.
    #[serde(default)]
    pub version: Option<i64>,
    /// The server timestamp (ISO 8601). Compare with your local clock to
    /// detect skew that could cause signature failures.
    #[serde(default)]
    pub timestamp: Option<String>,
    /// Whether the API is online.
    #[serde(default)]
    pub online: Option<bool>,
}