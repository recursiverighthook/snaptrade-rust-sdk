//! The account-information group: accounts, balances, positions, orders,
//! balance history, return rates, activities, and transactions.
//!
//! All endpoints here are user-scoped: they take a [`UserScope`], which is
//! ignored (and never sent on the wire) under Personal API key or OAuth
//! authentication.

use crate::auth::UserScope;
use crate::client::{Inner, encode_path_segment};
use crate::error::Result;
use crate::models::{
    Account, AccountOrdersV2Response, AccountOrder, AccountTransactionsResponse, AccountValueHistoryResponse,
    AccountBalancesV2Response, AllAccountOrdersResponse,
    AllAccountPositionsResponse, AllUserAccountsResponse, PaginatedUniversalActivity,
    RateOfReturnResponse, RecentOrdersResponse,
};
use crate::query::QueryBuilder;

/// Retrieve account information such as positions, balances, and orders.
#[derive(Clone)]
pub struct AccountInformationApi {
    inner: std::sync::Arc<Inner>,
}

impl AccountInformationApi {
    pub(crate) fn new(inner: std::sync::Arc<Inner>) -> Self {
        Self { inner }
    }

    /// `GET /accounts/all` — every account across all of the user's
    /// connections.
    ///
    /// Data is cached per the caller's plan (see the spec's
    /// `AccountInformation_listAllUserAccounts`).
    pub async fn list_all_user_accounts(&self, user: &UserScope) -> Result<AllUserAccountsResponse> {
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                "/accounts/all",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `GET /accounts/{accountId}/details` — one account's details.
    pub async fn get_account_details(&self, account_id: &str, user: &UserScope) -> Result<crate::models::ConnectionAccount> {
        let path = format!("/accounts/{}/details", encode_path_segment(account_id));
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

    /// `GET /accounts/{accountId}/balances/v2` — account balances (v2).
    pub async fn get_account_balances_v2(&self, account_id: &str, user: &UserScope) -> Result<AccountBalancesV2Response> {
        let path = format!("/accounts/{}/balances/v2", encode_path_segment(account_id));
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

    /// `GET /accounts/{accountId}/positions/all` — all positions in an
    /// account.
    pub async fn get_all_account_positions(&self, account_id: &str, user: &UserScope) -> Result<AllAccountPositionsResponse> {
        let path = format!("/accounts/{}/positions/all", encode_path_segment(account_id));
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

    /// `GET /accounts/{accountId}/orders/v2` — orders placed on an account
    /// (v2 shape), optionally filtered by status and recency.
    ///
    /// `state` filters by order status; `days` limits results to orders placed
    /// within the last N days.
    pub async fn get_user_account_orders_v2(
        &self,
        account_id: &str,
        state: Option<&str>,
        days: Option<i64>,
        user: &UserScope,
    ) -> Result<AccountOrdersV2Response> {
        let mut query = QueryBuilder::new();
        query.push_opt("state", state);
        if let Some(days) = days {
            query.push("days", &days.to_string());
        }
        let path = format!("/accounts/{}/orders/v2", encode_path_segment(account_id));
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

    /// `GET /accounts/{accountId}/orders/all` — all orders on an account,
    /// with data freshness.
    pub async fn get_all_account_orders(&self, account_id: &str, user: &UserScope) -> Result<AllAccountOrdersResponse> {
        let path = format!("/accounts/{}/orders/all", encode_path_segment(account_id));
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

    /// `GET /accounts/{accountId}/orders/{brokerageOrderId}` — one order by
    /// its brokerage order ID.
    pub async fn get_account_order(
        &self,
        account_id: &str,
        brokerage_order_id: &str,
        user: &UserScope,
    ) -> Result<AccountOrder> {
        let path = format!(
            "/accounts/{}/orders/{}",
            encode_path_segment(account_id),
            encode_path_segment(brokerage_order_id)
        );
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

    /// `GET /accounts/{accountId}/balanceHistory` — estimated account values
    /// over time.
    pub async fn get_account_balance_history(&self, account_id: &str, user: &UserScope) -> Result<AccountValueHistoryResponse> {
        let path = format!("/accounts/{}/balanceHistory", encode_path_segment(account_id));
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

    /// `GET /accounts/{accountId}/returnRates` — rate-of-return figures for
    /// an account.
    ///
    /// `timeframes` is an optional comma-separated list of `ALL`, `1Y`, `YTD`,
    /// `1M`, `1W`, `1D`. Omit to receive all six.
    pub async fn get_user_account_return_rates(
        &self,
        account_id: &str,
        timeframes: Option<&str>,
        user: &UserScope,
    ) -> Result<RateOfReturnResponse> {
        let mut query = QueryBuilder::new();
        query.push_opt("timeframes", timeframes);
        let path = format!("/accounts/{}/returnRates", encode_path_segment(account_id));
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

    /// `GET /accounts/{accountId}/activities` — normalized transactions
    /// across the account, paginated.
    #[allow(clippy::too_many_arguments)]
    pub async fn get_account_activities(
        &self,
        account_id: &str,
        start_date: Option<&str>,
        end_date: Option<&str>,
        transaction_type: Option<&str>,
        offset: Option<i64>,
        limit: Option<i64>,
        user: &UserScope,
    ) -> Result<PaginatedUniversalActivity> {
        let mut query = QueryBuilder::new();
        query.push_opt("startDate", start_date);
        query.push_opt("endDate", end_date);
        query.push_opt("type", transaction_type);
        if let Some(offset) = offset {
            query.push("offset", &offset.to_string());
        }
        if let Some(limit) = limit {
            query.push("limit", &limit.to_string());
        }
        let path = format!("/accounts/{}/activities", encode_path_segment(account_id));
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

    /// `GET /accounts/{accountId}/transactions` — the account's raw
    /// transactions, paginated.
    #[allow(clippy::too_many_arguments)]
    pub async fn get_account_transactions(
        &self,
        account_id: &str,
        start_date: Option<&str>,
        end_date: Option<&str>,
        transaction_type: Option<&str>,
        offset: Option<i64>,
        limit: Option<i64>,
        user: &UserScope,
    ) -> Result<AccountTransactionsResponse> {
        let mut query = QueryBuilder::new();
        query.push_opt("startDate", start_date);
        query.push_opt("endDate", end_date);
        query.push_opt("type", transaction_type);
        if let Some(offset) = offset {
            query.push("offset", &offset.to_string());
        }
        if let Some(limit) = limit {
            query.push("limit", &limit.to_string());
        }
        let path = format!("/accounts/{}/transactions", encode_path_segment(account_id));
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

    /// `GET /accounts/{accountId}/recentOrders` — orders executed in the last
    /// 24 hours (legacy shape).
    pub async fn get_user_account_recent_orders(&self, account_id: &str, user: &UserScope) -> Result<RecentOrdersResponse> {
        let path = format!("/accounts/{}/recentOrders", encode_path_segment(account_id));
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

    /// `GET /accounts` — accounts across all connections (legacy shape).
    pub async fn list_user_accounts(&self, user: &UserScope) -> Result<Vec<Account>> {
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                "/accounts",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::IdAndSecret,
                Some(user),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }
}
