//! The reference-data group: brokerages, institutions, instruments, symbols,
//! exchanges, and partner info.

use crate::client::{Inner, encode_path_segment};
use crate::error::Result;
use crate::models::{
    Brokerage, BrokerageAuthorizationTypeReadOnly, BrokerageInstrumentsResponse, Exchange,
    Institution, PaginatedInstitutionInstruments, PartnerData,
    UniversalSymbol,
};
use crate::query::QueryBuilder;

/// Retrieve reference data: brokerages, institutions, symbols, exchanges.
#[derive(Clone)]
pub struct ReferenceDataApi {
    inner: std::sync::Arc<Inner>,
}

impl ReferenceDataApi {
    pub(crate) fn new(inner: std::sync::Arc<Inner>) -> Self {
        Self { inner }
    }

    /// `GET /snapTrade/partners` — information about the calling partner.
    pub async fn get_partner_info(&self) -> Result<PartnerData> {
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                "/snapTrade/partners",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `GET /reference/brokerages` — all brokerages available to the partner.
    pub async fn list_all_brokerages(&self) -> Result<Vec<Brokerage>> {
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                "/brokerages",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `GET /reference/institutions` — all institutions available to the
    /// partner.
    pub async fn list_institutions(&self) -> Result<Vec<Institution>> {
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                "/institutions",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `GET /institutions/{slug}/instruments` — paginated instruments an
    /// institution lists, with per-instrument trading allowances.
    pub async fn list_institution_instruments(
        &self,
        slug: &str,
        kind: Option<&str>,
        offset: Option<i64>,
        limit: Option<i64>,
    ) -> Result<PaginatedInstitutionInstruments> {
        let mut query = QueryBuilder::new();
        query.push_opt("kind", kind);
        if let Some(offset) = offset {
            query.push("offset", &offset.to_string());
        }
        if let Some(limit) = limit {
            query.push("limit", &limit.to_string());
        }
        let path = format!("/institutions/{}/instruments", encode_path_segment(slug));
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                &path,
                query,
                None,
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `GET /brokerages/{brokerage}/instruments` — a brokerage's instrument
    /// list.
    pub async fn list_all_brokerage_instruments(&self, brokerage: &str) -> Result<BrokerageInstrumentsResponse> {
        let path = format!("/brokerages/{}/instruments", encode_path_segment(brokerage));
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                &path,
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `GET /reference/brokerageAuthorizationTypes` — the read/trade
    /// authorization types each brokerage supports.
    pub async fn list_all_brokerage_authorization_types(&self) -> Result<Vec<BrokerageAuthorizationTypeReadOnly>> {
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                "/brokerageAuthorizationTypes",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `GET /exchanges` — all exchanges.
    pub async fn get_stock_exchanges(&self) -> Result<Vec<Exchange>> {
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                "/exchanges",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /symbols` — search universal symbols by substring (ticker or
    /// name). Returns at most the first 20 matches.
    pub async fn get_symbols(&self, substring: &str) -> Result<Vec<UniversalSymbol>> {
        let body = serde_json::json!({ "substring": substring });
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                "/symbols",
                QueryBuilder::new(),
                Some(&body),
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `GET /symbols/{query}` — one symbol's detail by ticker or universal
    /// symbol ID.
    pub async fn get_symbols_by_ticker(&self, query: &str) -> Result<UniversalSymbol> {
        let path = format!("/symbols/{}", encode_path_segment(query));
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                &path,
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }
}
