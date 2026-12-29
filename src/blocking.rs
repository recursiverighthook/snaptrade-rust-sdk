//! A synchronous facade over the async [`SnaptradeClient`].
//!
//! Enabled by the default `blocking` feature. [`BlockingClient`] owns a
//! multi-threaded Tokio runtime and exposes the core operations as blocking
//! methods:
//!
//! ```no_run
//! use snaptrade::blocking::BlockingClient;
//!
//! # fn docs() -> Result<(), snaptrade::Error> {
//! let client = BlockingClient::new(
//!     snaptrade::SnaptradeClient::builder()
//!         .commercial_api_key("YOUR_CLIENT_ID", "YOUR_CONSUMER_KEY")
//!         .build()?,
//! )?;
//!
//! let status = client.check_api_status()?;
//! # Ok(())
//! # }
//! ```
//!
//! Every blocking method simply drives the corresponding async method on the
//! internal runtime. If you already run a Tokio runtime (or want full control
//! over it), use the async client directly — it is always available via
//! [`BlockingClient::client`].

use crate::SnaptradeClient;
use crate::error::Result;

/// A synchronous wrapper around [`SnaptradeClient`].
pub struct BlockingClient {
    rt: tokio::runtime::Runtime,
    client: SnaptradeClient,
}

impl BlockingClient {
    /// Wraps an already-built async client, creating a shared multi-threaded
    /// runtime for blocking calls.
    pub fn new(client: SnaptradeClient) -> Result<Self> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(|e| crate::Error::Config(format!("failed to build Tokio runtime: {e}")))?;
        Ok(Self { rt, client })
    }

    /// Builds the underlying async client with the given builder, then wraps
    /// it.
    pub fn from_builder(builder: crate::SnaptradeClientBuilder) -> Result<Self> {
        Self::new(builder.build()?)
    }

    /// Builds the underlying async client.
    pub fn builder() -> crate::SnaptradeClientBuilder {
        SnaptradeClient::builder()
    }

    /// The underlying async client, for operations this facade does not wrap.
    pub fn client(&self) -> &SnaptradeClient {
        &self.client
    }

    /// Runs any future on the internal runtime, blocking the current thread.
    ///
    /// Escape hatch for operations the facade does not wrap.
    pub fn block_on<T>(&self, future: impl std::future::Future<Output = T>) -> T {
        self.rt.block_on(future)
    }
}

// --- API status -------------------------------------------------------------

impl BlockingClient {
    /// `GET /` — blocking. See [`crate::api::ApiStatusApi::check`].
    pub fn check_api_status(&self) -> Result<crate::models::Status> {
        self.rt.block_on(self.client.api_status.check())
    }
}

// --- Authentication -----------------------------------------------------------

impl BlockingClient {
    /// Blocking. See [`crate::api::AuthenticationApi::list_users`].
    pub fn list_users(&self) -> Result<Vec<String>> {
        self.rt.block_on(self.client.authentication.list_users())
    }

    /// Blocking. See [`crate::api::AuthenticationApi::register_user`].
    pub fn register_user(&self, user_id: &str) -> Result<crate::models::UserIDAndSecret> {
        self.rt.block_on(self.client.authentication.register_user(user_id))
    }

    /// Blocking. See [`crate::api::AuthenticationApi::delete_user`].
    pub fn delete_user(&self, user_id: &str) -> Result<crate::models::DeleteUserResponse> {
        self.rt.block_on(self.client.authentication.delete_user(user_id))
    }

    /// Blocking. See [`crate::api::AuthenticationApi::login_user`].
    pub fn login_user(
        &self,
        user_id: &str,
        body: &crate::models::LoginUserRequest,
    ) -> Result<crate::models::LoginResponse> {
        self.rt.block_on(self.client.authentication.login_user(user_id, body))
    }

    /// Blocking. See [`crate::api::AuthenticationApi::reset_user_secret`].
    pub fn reset_user_secret(&self, user_id: &str) -> Result<crate::models::UserIDAndSecret> {
        self.rt.block_on(self.client.authentication.reset_user_secret(user_id))
    }
}

// --- Connections ----------------------------------------------------------------

impl BlockingClient {
    /// Blocking. See [`crate::api::ConnectionsApi::list`].
    pub fn list_connections(&self, user: &crate::auth::UserScope) -> Result<Vec<crate::models::BrokerageAuthorization>> {
        self.rt.block_on(self.client.connections.list(user))
    }

    /// Blocking. See [`crate::api::ConnectionsApi::detail`].
    pub fn connection_detail(&self, authorization_id: &str, user: &crate::auth::UserScope) -> Result<crate::models::BrokerageAuthorization> {
        self.rt.block_on(self.client.connections.detail(authorization_id, user))
    }

    /// Blocking. See [`crate::api::ConnectionsApi::delete`].
    pub fn delete_connection(&self, connection_id: &str, user: &crate::auth::UserScope) -> Result<crate::models::DeleteConnectionConfirmation> {
        self.rt.block_on(self.client.connections.delete(connection_id, user))
    }

    /// Blocking. See [`crate::api::ConnectionsApi::refresh`].
    pub fn refresh_connection(&self, authorization_id: &str, user: &crate::auth::UserScope) -> Result<crate::models::RefreshConfirmation> {
        self.rt.block_on(self.client.connections.refresh(authorization_id, user))
    }

    /// Blocking. See [`crate::api::ConnectionsApi::sync_transactions`].
    pub fn sync_transactions(&self, authorization_id: &str, user: &crate::auth::UserScope) -> Result<crate::models::TransactionsSyncConfirmation> {
        self.rt.block_on(self.client.connections.sync_transactions(authorization_id, user))
    }

    /// Blocking. See [`crate::api::ConnectionsApi::disable`].
    pub fn disable_connection(&self, authorization_id: &str, user: &crate::auth::UserScope) -> Result<crate::models::DisableConfirmation> {
        self.rt.block_on(self.client.connections.disable(authorization_id, user))
    }

    /// Blocking. See [`crate::api::ConnectionsApi::list_accounts`].
    pub fn list_connection_accounts(&self, connection_id: &str, user: &crate::auth::UserScope) -> Result<crate::models::ConnectionAccountsResponse> {
        self.rt.block_on(self.client.connections.list_accounts(connection_id, user))
    }

    /// Blocking. See [`crate::api::ConnectionsApi::return_rates`].
    pub fn connection_return_rates(&self, authorization_id: &str, timeframes: Option<&str>, user: &crate::auth::UserScope) -> Result<crate::models::RateOfReturnResponse> {
        self.rt.block_on(self.client.connections.return_rates(authorization_id, timeframes, user))
    }
}

// --- Account information ----------------------------------------------------------

impl BlockingClient {
    /// Blocking. See [`crate::api::AccountInformationApi::list_all_user_accounts`].
    pub fn list_all_user_accounts(&self, user: &crate::auth::UserScope) -> Result<crate::models::AllUserAccountsResponse> {
        self.rt.block_on(self.client.account_information.list_all_user_accounts(user))
    }

    /// Blocking. See [`crate::api::AccountInformationApi::get_account_details`].
    pub fn get_account_details(&self, account_id: &str, user: &crate::auth::UserScope) -> Result<crate::models::ConnectionAccount> {
        self.rt.block_on(self.client.account_information.get_account_details(account_id, user))
    }

    /// Blocking. See [`crate::api::AccountInformationApi::get_account_balances_v2`].
    pub fn get_account_balances_v2(&self, account_id: &str, user: &crate::auth::UserScope) -> Result<crate::models::AccountBalancesV2Response> {
        self.rt.block_on(self.client.account_information.get_account_balances_v2(account_id, user))
    }

    /// Blocking. See [`crate::api::AccountInformationApi::get_all_account_positions`].
    pub fn get_all_account_positions(&self, account_id: &str, user: &crate::auth::UserScope) -> Result<crate::models::AllAccountPositionsResponse> {
        self.rt.block_on(self.client.account_information.get_all_account_positions(account_id, user))
    }

    /// Blocking. See [`crate::api::AccountInformationApi::get_user_account_orders_v2`].
    pub fn get_user_account_orders_v2(&self, account_id: &str, state: Option<&str>, days: Option<i64>, user: &crate::auth::UserScope) -> Result<crate::models::AccountOrdersV2Response> {
        self.rt.block_on(self.client.account_information.get_user_account_orders_v2(account_id, state, days, user))
    }

    /// Blocking. See [`crate::api::AccountInformationApi::get_all_account_orders`].
    pub fn get_all_account_orders(&self, account_id: &str, user: &crate::auth::UserScope) -> Result<crate::models::AllAccountOrdersResponse> {
        self.rt.block_on(self.client.account_information.get_all_account_orders(account_id, user))
    }

    /// Blocking. See [`crate::api::AccountInformationApi::get_account_order`].
    pub fn get_account_order(&self, account_id: &str, brokerage_order_id: &str, user: &crate::auth::UserScope) -> Result<crate::models::AccountOrder> {
        self.rt.block_on(self.client.account_information.get_account_order(account_id, brokerage_order_id, user))
    }

    /// Blocking. See [`crate::api::AccountInformationApi::get_account_balance_history`].
    pub fn get_account_balance_history(&self, account_id: &str, user: &crate::auth::UserScope) -> Result<crate::models::AccountValueHistoryResponse> {
        self.rt.block_on(self.client.account_information.get_account_balance_history(account_id, user))
    }

    /// Blocking. See [`crate::api::AccountInformationApi::get_user_account_return_rates`].
    pub fn get_user_account_return_rates(&self, account_id: &str, timeframes: Option<&str>, user: &crate::auth::UserScope) -> Result<crate::models::RateOfReturnResponse> {
        self.rt.block_on(self.client.account_information.get_user_account_return_rates(account_id, timeframes, user))
    }

    /// Blocking. See [`crate::api::AccountInformationApi::get_account_activities`].
    #[allow(clippy::too_many_arguments)]
    pub fn get_account_activities(&self, account_id: &str, start_date: Option<&str>, end_date: Option<&str>, transaction_type: Option<&str>, offset: Option<i64>, limit: Option<i64>, user: &crate::auth::UserScope) -> Result<crate::models::PaginatedUniversalActivity> {
        self.rt.block_on(self.client.account_information.get_account_activities(account_id, start_date, end_date, transaction_type, offset, limit, user))
    }

    /// Blocking. See [`crate::api::AccountInformationApi::get_account_transactions`].
    #[allow(clippy::too_many_arguments)]
    pub fn get_account_transactions(&self, account_id: &str, start_date: Option<&str>, end_date: Option<&str>, transaction_type: Option<&str>, offset: Option<i64>, limit: Option<i64>, user: &crate::auth::UserScope) -> Result<crate::models::AccountTransactionsResponse> {
        self.rt.block_on(self.client.account_information.get_account_transactions(account_id, start_date, end_date, transaction_type, offset, limit, user))
    }

    /// Blocking. See [`crate::api::AccountInformationApi::get_user_account_recent_orders`].
    pub fn get_user_account_recent_orders(&self, account_id: &str, user: &crate::auth::UserScope) -> Result<crate::models::RecentOrdersResponse> {
        self.rt.block_on(self.client.account_information.get_user_account_recent_orders(account_id, user))
    }

    /// Blocking. See [`crate::api::AccountInformationApi::list_user_accounts`].
    pub fn list_user_accounts(&self, user: &crate::auth::UserScope) -> Result<Vec<crate::models::Account>> {
        self.rt.block_on(self.client.account_information.list_user_accounts(user))
    }
}

// --- Trading ----------------------------------------------------------------------------

impl BlockingClient {
    /// Blocking. See [`crate::api::TradingApi::place_order`].
    pub fn place_order(&self, trade_id: &str, form: &crate::models::ManualTradeForm, user: &crate::auth::UserScope) -> Result<crate::models::AccountOrderRecord> {
        self.rt.block_on(self.client.trading.place_order(trade_id, form, user))
    }

    /// Blocking. See [`crate::api::TradingApi::place_force_order`].
    pub fn place_force_order(&self, form: &crate::models::ManualTradeFormWithOptions, user: &crate::auth::UserScope) -> Result<crate::models::AccountOrderRecord> {
        self.rt.block_on(self.client.trading.place_force_order(form, user))
    }

    /// Blocking. See [`crate::api::TradingApi::get_order_impact`].
    pub fn get_order_impact(&self, form: &crate::models::ManualTradeForm, user: &crate::auth::UserScope) -> Result<crate::models::ManualTradeAndImpact> {
        self.rt.block_on(self.client.trading.get_order_impact(form, user))
    }

    /// Blocking. See [`crate::api::TradingApi::place_simple_order`].
    pub fn place_simple_order(&self, account_id: &str, form: &crate::models::SimpleTradeForm, user: &crate::auth::UserScope) -> Result<crate::models::SimpleTradeResponse> {
        self.rt.block_on(self.client.trading.place_simple_order(account_id, form, user))
    }

    /// Blocking. See [`crate::api::TradingApi::place_complex_order`].
    pub fn place_complex_order(&self, account_id: &str, form: &crate::models::ManualTradeFormComplex, user: &crate::auth::UserScope) -> Result<crate::models::ComplexOrderResponse> {
        self.rt.block_on(self.client.trading.place_complex_order(account_id, form, user))
    }

    /// Blocking. See [`crate::api::TradingApi::place_mleg_order`].
    pub fn place_mleg_order(&self, account_id: &str, form: &crate::models::MlegTradeForm, user: &crate::auth::UserScope) -> Result<crate::models::MlegOrderResponse> {
        self.rt.block_on(self.client.trading.place_mleg_order(account_id, form, user))
    }

    /// Blocking. See [`crate::api::TradingApi::place_crypto_order`].
    pub fn place_crypto_order(&self, account_id: &str, form: &crate::models::CryptoOrderForm, user: &crate::auth::UserScope) -> Result<crate::models::AccountOrderRecord> {
        self.rt.block_on(self.client.trading.place_crypto_order(account_id, form, user))
    }

    /// Blocking. See [`crate::api::TradingApi::replace_order`].
    pub fn replace_order(&self, account_id: &str, form: &crate::models::ManualTradeReplaceForm, user: &crate::auth::UserScope) -> Result<crate::models::AccountOrderRecord> {
        self.rt.block_on(self.client.trading.replace_order(account_id, form, user))
    }

    /// Blocking. See [`crate::api::TradingApi::cancel_order`].
    pub fn cancel_order(&self, account_id: &str, request: &crate::models::CancelOrderRequest, user: &crate::auth::UserScope) -> Result<crate::models::CancelOrderResponse> {
        self.rt.block_on(self.client.trading.cancel_order(account_id, request, user))
    }
}

// --- Reference data --------------------------------------------------------------------------

impl BlockingClient {
    /// Blocking. See [`crate::api::ReferenceDataApi::get_partner_info`].
    pub fn get_partner_info(&self) -> Result<crate::models::PartnerData> {
        self.rt.block_on(self.client.reference_data.get_partner_info())
    }

    /// Blocking. See [`crate::api::ReferenceDataApi::list_all_brokerages`].
    pub fn list_all_brokerages(&self) -> Result<Vec<crate::models::Brokerage>> {
        self.rt.block_on(self.client.reference_data.list_all_brokerages())
    }

    /// Blocking. See [`crate::api::ReferenceDataApi::list_institutions`].
    pub fn list_institutions(&self) -> Result<Vec<crate::models::Institution>> {
        self.rt.block_on(self.client.reference_data.list_institutions())
    }

    /// Blocking. See [`crate::api::ReferenceDataApi::get_stock_exchanges`].
    pub fn get_stock_exchanges(&self) -> Result<Vec<crate::models::Exchange>> {
        self.rt.block_on(self.client.reference_data.get_stock_exchanges())
    }

    /// Blocking. See [`crate::api::ReferenceDataApi::get_symbols`].
    pub fn get_symbols(&self, substring: &str) -> Result<Vec<crate::models::UniversalSymbol>> {
        self.rt.block_on(self.client.reference_data.get_symbols(substring))
    }

    /// Blocking. See [`crate::api::ReferenceDataApi::get_symbols_by_ticker`].
    pub fn get_symbols_by_ticker(&self, query: &str) -> Result<crate::models::UniversalSymbol> {
        self.rt.block_on(self.client.reference_data.get_symbols_by_ticker(query))
    }
}

// --- Management ---------------------------------------------------------------------------------

impl BlockingClient {
    /// Blocking. See [`crate::api::ManagementApi::get_stats`].
    pub fn get_stats(&self) -> Result<crate::models::ConnectedAssetPartnerStats> {
        self.rt.block_on(self.client.management.get_stats())
    }
}
