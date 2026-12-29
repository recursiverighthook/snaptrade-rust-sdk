//! Reference-data types: brokerages, institutions, symbols, exchanges.

use serde::{Deserialize, Serialize};

use super::accounts::Instrument;
use super::common::PaginationDetails;

/// A brokerage available on SnapTrade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Brokerage {
    /// The ID.
    #[serde(default)]
    pub id: Option<String>,
    /// The brokerage name.
    #[serde(default)]
    pub name: Option<String>,
    /// The brokerage's URL.
    #[serde(default)]
    pub url: Option<String>,
    /// The brokerage's retail site URL.
    #[serde(default)]
    pub retail_site: Option<String>,
    /// Whether trading is supported.
    #[serde(default)]
    pub supports_trading: Option<bool>,
    /// The brokerage slug used by the Connection Portal.
    #[serde(default)]
    pub slug: Option<String>,
    /// Whether this brokerage is available for the current partner.
    #[serde(default)]
    pub is_available: Option<bool>,
    /// Whether the brokerage is enabled for the current partner.
    #[serde(default)]
    pub enabled: Option<bool>,
    /// Deprecated.
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
    /// The connection count.
    #[serde(default)]
    pub connection_count: Option<i64>,
    /// Whether the brokerage requires a partner key.
    #[serde(default)]
    pub requires_partner_key: Option<bool>,
    /// Whether the brokerage is deprecated.
    #[serde(default)]
    pub is_deprecated: Option<bool>,
    /// Whether trading is supported by the brokerage.
    #[serde(default)]
    pub is_trading_supported: Option<bool>,
    /// Whether this brokerage is a sandbox.
    #[serde(default)]
    pub is_sandbox: Option<bool>,
    /// The brokerage's region.
    #[serde(default)]
    pub region: Option<String>,
    /// Whether this brokerage is available for personal API keys.
    #[serde(default)]
    pub is_personal_api_key_supported: Option<bool>,
}

/// A paginated list of brokerages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrokeragesResponse {
    /// The brokerages.
    pub results: Vec<Brokerage>,
    /// Pagination metadata, when the endpoint paginates.
    #[serde(default)]
    pub pagination: Option<PaginationDetails>,
}

/// An institution (bank or brokerage) available on SnapTrade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Institution {
    /// The institution ID.
    #[serde(default)]
    pub id: Option<String>,
    /// The institution name.
    #[serde(default)]
    pub name: Option<String>,
    /// The institution's URL.
    #[serde(default)]
    pub url: Option<String>,
    /// The institution's retail site URL.
    #[serde(default)]
    pub retail_site: Option<String>,
    /// The institution slug.
    #[serde(default)]
    pub slug: Option<String>,
    /// Whether trading is supported.
    #[serde(default)]
    pub supports_trading: Option<bool>,
    /// Whether the institution is available.
    #[serde(default)]
    pub is_available: Option<bool>,
    /// Deprecated.
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
}

/// A paginated list of institutions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InstitutionsResponse {
    /// The institutions.
    pub results: Vec<Institution>,
    /// Pagination metadata, when the endpoint paginates.
    #[serde(default)]
    pub pagination: Option<PaginationDetails>,
}

/// A tradable symbol known to SnapTrade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniversalSymbol {
    /// The universal symbol ID (UUID).
    #[serde(default)]
    pub id: Option<String>,
    /// The trading ticker symbol.
    #[serde(default)]
    pub symbol: Option<String>,
    /// The raw symbol.
    #[serde(default)]
    pub raw_symbol: Option<String>,
    /// The name of the security.
    #[serde(default)]
    pub name: Option<String>,
    /// The currency.
    #[serde(default)]
    pub currency: Option<serde_json::Value>,
    /// The instrument kind (e.g. `stock`, `etf`, `option`).
    #[serde(default)]
    pub kind: Option<String>,
    /// The FIGI identifier.
    #[serde(default)]
    pub figi: Option<String>,
    /// Whether the symbol is tradable.
    #[serde(default)]
    pub is_tradable: Option<bool>,
}

/// A paginated list of universal symbols.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UniversalSymbolsResponse {
    /// The symbols.
    pub results: Vec<UniversalSymbol>,
    /// Pagination metadata, when the endpoint paginates.
    #[serde(default)]
    pub pagination: Option<PaginationDetails>,
}

/// An exchange.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Exchange {
    /// The exchange ID.
    #[serde(default)]
    pub id: Option<String>,
    /// The exchange code.
    #[serde(default)]
    pub code: Option<String>,
    /// The exchange MIC code.
    #[serde(default)]
    pub mic_code: Option<String>,
    /// The exchange name.
    #[serde(default)]
    pub name: Option<String>,
    /// The exchange timezone.
    #[serde(default)]
    pub timezone: Option<String>,
    /// The trading start time.
    #[serde(default)]
    pub start_time: Option<String>,
    /// The trading close time.
    #[serde(default)]
    pub close_time: Option<String>,
    /// The exchange suffix.
    #[serde(default)]
    pub suffix: Option<String>,
}

/// Information about the partner (integration) using the API
/// (`GET /snapTrade/partners`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartnerData {
    /// The partner name.
    #[serde(default)]
    pub name: Option<String>,
    /// The partner slug.
    #[serde(default)]
    pub slug: Option<String>,
    /// Deprecated.
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
}

/// An instrument an institution lists, and what the institution allows for it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InstitutionInstrument {
    /// The instrument.
    pub instrument: Instrument,
    /// What the institution allows for the instrument.
    #[serde(default)]
    pub trading: Option<serde_json::Value>,
}

/// A paginated list of the instruments an institution lists.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaginatedInstitutionInstruments {
    /// The instruments.
    pub data: Vec<InstitutionInstrument>,
    /// Pagination metadata.
    #[serde(default)]
    pub pagination: Option<PaginationDetails>,
}

/// An instrument a brokerage lists.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrokerageInstrument {
    /// The trading ticker symbol.
    pub symbol: String,
    /// The exchange MIC code.
    #[serde(default)]
    pub exchange_mic: Option<String>,
    /// Whether the instrument is tradeable.
    #[serde(default)]
    pub tradeable: Option<bool>,
    /// Whether the instrument is fractionable.
    #[serde(default)]
    pub fractionable: Option<bool>,
    /// The universal symbol ID, if known.
    #[serde(default)]
    pub universal_symbol_id: Option<String>,
}

/// A brokerage's instrument list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrokerageInstrumentsResponse {
    /// The instruments.
    pub instruments: Vec<BrokerageInstrument>,
}

/// The read/trade authorization types a brokerage supports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrokerageAuthorizationTypeReadOnly {
    /// The type ID.
    #[serde(default)]
    pub id: Option<String>,
    /// The authorization type: `read` or `trade`.
    #[serde(default)]
    pub r#type: Option<String>,
    /// The underlying authentication mechanism: `OAUTH`, `SCRAPE`,
    /// `UNOFFICIAL_API`, or `TOKEN`.
    #[serde(default)]
    pub auth_type: Option<String>,
    /// The brokerage.
    #[serde(default)]
    pub brokerage: Option<Brokerage>,
}
