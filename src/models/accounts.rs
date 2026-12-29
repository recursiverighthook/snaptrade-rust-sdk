//! Account, position, order, activity, and transaction types.

use serde::{Deserialize, Serialize};

use super::common::{MoneyAmount, PaginationDetails};

/// A single account under a connection, from the `kind`-discriminated union
/// used by connection account listings.
///
/// Use the variant (or [`kind_str`](Self::kind_str)) to determine which schema
/// is present. `investment`, `deposit`, `line_of_credit`, `annuity`,
/// `mortgage`, and `stock_plan` are implemented today. Stock plan accounts are
/// returned with this kind only for partners SnapTrade has enabled it for;
/// until then they are returned as [`Investment`](ConnectionAccount::Investment).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ConnectionAccount {
    Investment(InvestmentAccount),
    Deposit(DepositAccount),
    LineOfCredit(LineOfCreditAccount),
    Annuity(AnnuityAccount),
    Mortgage(MortgageAccount),
    StockPlan(StockPlanAccount),
}

impl ConnectionAccount {
    /// The discriminant value (`investment`, `deposit`, ...).
    pub fn kind_str(&self) -> &'static str {
        match self {
            ConnectionAccount::Investment(_) => "investment",
            ConnectionAccount::Deposit(_) => "deposit",
            ConnectionAccount::LineOfCredit(_) => "line_of_credit",
            ConnectionAccount::Annuity(_) => "annuity",
            ConnectionAccount::Mortgage(_) => "mortgage",
            ConnectionAccount::StockPlan(_) => "stock_plan",
        }
    }

    /// The account ID (UUID), common to every account kind.
    pub fn account_id(&self) -> &str {
        match self {
            ConnectionAccount::Investment(a) => &a.id,
            ConnectionAccount::Deposit(a) => &a.id,
            ConnectionAccount::LineOfCredit(a) => &a.id,
            ConnectionAccount::Annuity(a) => &a.id,
            ConnectionAccount::Mortgage(a) => &a.id,
            ConnectionAccount::StockPlan(a) => &a.id,
        }
    }
}

/// An investment account under a connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InvestmentAccount {
    /// Always `investment`.
    pub kind: AccountKindInvestment,
    /// The account ID (UUID) used to reference the account in SnapTrade.
    pub id: String,
    /// The connection (brokerage authorization) this account belongs to.
    pub connection_id: String,
    /// The account status: `open`, `closed`, `archived`, or `unavailable`.
    #[serde(default)]
    pub status: Option<String>,
    /// A display name for the account.
    #[serde(default)]
    pub display_name: Option<String>,
    /// The brokerage-assigned account number, masked for security.
    pub masked_account_number: String,
    /// A stable, unique account identifier provided by the institution.
    #[serde(default)]
    pub institution_account_id: Option<String>,
    /// The institution ID (UUID).
    #[serde(default)]
    pub institution_id: Option<String>,
    /// When the account was opened at the brokerage (ISO 8601).
    #[serde(default)]
    pub opening_date: Option<String>,
    /// When the account was funded (ISO 8601). Only populated for brokerages
    /// that expose this data.
    #[serde(default)]
    pub funding_date: Option<String>,
    /// Sync status between SnapTrade and the institution.
    pub sync_status: ConnectionAccountSyncStatus,
    /// The brokerage-native account type.
    #[serde(default)]
    pub raw_type: Option<String>,
    /// Whether the account is a cash or margin account, normalized across
    /// institutions: `cash`, `margin`, or `unknown`.
    #[serde(default)]
    pub cash_or_margin: Option<String>,
    /// Whether the account is a paper (simulated) trading account.
    pub is_paper: bool,
    /// The account's net value.
    #[serde(default)]
    pub net_value: Option<MoneyAmount>,
}

/// A deposit account (checking, savings) under a connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DepositAccount {
    /// Always `deposit`.
    pub kind: AccountKindDeposit,
    /// The account ID (UUID).
    pub id: String,
    /// The connection this account belongs to.
    pub connection_id: String,
    /// The account status.
    #[serde(default)]
    pub status: Option<String>,
    /// A display name for the account.
    #[serde(default)]
    pub display_name: Option<String>,
    /// The brokerage-assigned account number, masked.
    pub masked_account_number: String,
    /// A stable, unique account identifier provided by the institution.
    #[serde(default)]
    pub institution_account_id: Option<String>,
    /// The institution ID (UUID).
    #[serde(default)]
    pub institution_id: Option<String>,
    /// When the account was opened (ISO 8601).
    #[serde(default)]
    pub opening_date: Option<String>,
    /// Sync status between SnapTrade and the institution.
    pub sync_status: DepositAccountSyncStatus,
    /// The brokerage-native account type.
    #[serde(default)]
    pub raw_type: Option<String>,
    /// The account's net value.
    #[serde(default)]
    pub net_value: Option<MoneyAmount>,
}

/// A line-of-credit account (e.g. a credit card) under a connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LineOfCreditAccount {
    /// Always `line_of_credit`.
    pub kind: AccountKindLineOfCredit,
    /// The account ID (UUID).
    pub id: String,
    /// The connection this account belongs to.
    pub connection_id: String,
    /// The account status.
    #[serde(default)]
    pub status: Option<String>,
    /// A display name for the account.
    #[serde(default)]
    pub display_name: Option<String>,
    /// The brokerage-assigned account number, masked.
    pub masked_account_number: String,
    /// A stable, unique account identifier provided by the institution.
    #[serde(default)]
    pub institution_account_id: Option<String>,
    /// The institution ID (UUID).
    #[serde(default)]
    pub institution_id: Option<String>,
    /// When the account was opened (ISO 8601).
    #[serde(default)]
    pub opening_date: Option<String>,
    /// Sync status between SnapTrade and the institution.
    pub sync_status: DepositAccountSyncStatus,
    /// The brokerage-native account type.
    #[serde(default)]
    pub raw_type: Option<String>,
    /// The account's net value (negative principal owed).
    #[serde(default)]
    pub net_value: Option<MoneyAmount>,
    /// The minimum payment amount.
    #[serde(default)]
    pub minimum_payment_amount: Option<MoneyAmount>,
    /// The available credit.
    #[serde(default)]
    pub available_credit: Option<MoneyAmount>,
    /// The next payment date (YYYY-MM-DD).
    #[serde(default)]
    pub next_payment_date: Option<String>,
}

/// An annuity contract account under a connection. `net_value` is the
/// contract's surrender/cash value, not available cash.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnnuityAccount {
    /// Always `annuity`.
    pub kind: AccountKindAnnuity,
    /// The account ID (UUID).
    pub id: String,
    /// The connection this account belongs to.
    pub connection_id: String,
    /// The account status.
    #[serde(default)]
    pub status: Option<String>,
    /// A display name for the account.
    #[serde(default)]
    pub display_name: Option<String>,
    /// The brokerage-assigned account number, masked.
    pub masked_account_number: String,
    /// A stable, unique account identifier provided by the institution.
    #[serde(default)]
    pub institution_account_id: Option<String>,
    /// The institution ID (UUID).
    #[serde(default)]
    pub institution_id: Option<String>,
    /// When the account was opened (ISO 8601).
    #[serde(default)]
    pub opening_date: Option<String>,
    /// Sync status for the contract's value.
    pub sync_status: AnnuityAccountSyncStatus,
    /// The brokerage-native account type.
    #[serde(default)]
    pub raw_type: Option<String>,
    /// The contract's surrender/cash value.
    #[serde(default)]
    pub net_value: Option<MoneyAmount>,
}

/// A mortgage account under a connection. `net_value` is negative principal
/// owed, excluding escrow.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MortgageAccount {
    /// Always `mortgage`.
    pub kind: AccountKindMortgage,
    /// The account ID (UUID).
    pub id: String,
    /// The connection this account belongs to.
    pub connection_id: String,
    /// The account status.
    #[serde(default)]
    pub status: Option<String>,
    /// A display name for the account.
    #[serde(default)]
    pub display_name: Option<String>,
    /// The brokerage-assigned account number, masked.
    pub masked_account_number: String,
    /// A stable, unique account identifier provided by the institution.
    #[serde(default)]
    pub institution_account_id: Option<String>,
    /// The institution ID (UUID).
    #[serde(default)]
    pub institution_id: Option<String>,
    /// When the account was opened (ISO 8601).
    #[serde(default)]
    pub opening_date: Option<String>,
    /// Sync status between SnapTrade and the institution.
    pub sync_status: DepositAccountSyncStatus,
    /// The brokerage-native account type.
    #[serde(default)]
    pub raw_type: Option<String>,
    /// Negative principal owed, excluding escrow.
    #[serde(default)]
    pub net_value: Option<MoneyAmount>,
}

/// An equity compensation account under a connection (RSUs, ESOP, etc.).
/// Stock plan accounts do not place orders.
///
/// **Beta:** only identified for Fidelity and Schwab connections and returned
/// with this kind only for enabled partners; until then these accounts are
/// returned as [`Investment`](ConnectionAccount::Investment).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StockPlanAccount {
    /// Always `stock_plan`.
    pub kind: AccountKindStockPlan,
    /// The account ID (UUID).
    pub id: String,
    /// The connection this account belongs to.
    pub connection_id: String,
    /// The account status.
    #[serde(default)]
    pub status: Option<String>,
    /// A display name for the account.
    #[serde(default)]
    pub display_name: Option<String>,
    /// The brokerage-assigned account number, masked.
    pub masked_account_number: String,
    /// A stable, unique account identifier provided by the institution.
    #[serde(default)]
    pub institution_account_id: Option<String>,
    /// The institution ID (UUID).
    #[serde(default)]
    pub institution_id: Option<String>,
    /// When the account was opened (ISO 8601).
    #[serde(default)]
    pub opening_date: Option<String>,
    /// Sync status between SnapTrade and the institution.
    pub sync_status: StockPlanAccountSyncStatus,
    /// The brokerage-native account type.
    #[serde(default)]
    pub raw_type: Option<String>,
    /// The kind of award plan the account holds, normalized across
    /// institutions: `restricted_stock_unit`, `employee_stock_option`,
    /// `stock_appreciation_right`, `restricted_stock_award`,
    /// `performance_award`, `espp`, or `other`.
    #[serde(default)]
    pub plan_type: Option<String>,
    /// The vested value.
    #[serde(default)]
    pub vested_value: Option<MoneyAmount>,
    /// The unvested value.
    #[serde(default)]
    pub unvested_value: Option<MoneyAmount>,
    /// The net value.
    #[serde(default)]
    pub net_value: Option<MoneyAmount>,
}

// --- Account kind discriminants -----------------------------------------

macro_rules! account_kind {
    ($name:ident, $value:literal) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name;
        impl $name {
            /// The discriminant value.
            pub const VALUE: &'static str = $value;
        }
        impl serde::ser::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_str($value)
            }
        }
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let value = <String as serde::Deserialize>::deserialize(d)?;
                if value == $value {
                    Ok(Self)
                } else {
                    Err(serde::de::Error::custom(format!(
                        "expected {:?}, got {:?}",
                        $value, value
                    )))
                }
            }
        }
    };
}

account_kind!(AccountKindInvestment, "investment");
account_kind!(AccountKindDeposit, "deposit");
account_kind!(AccountKindLineOfCredit, "line_of_credit");
account_kind!(AccountKindAnnuity, "annuity");
account_kind!(AccountKindMortgage, "mortgage");
account_kind!(AccountKindStockPlan, "stock_plan");

// --- Sync statuses -------------------------------------------------------

/// Status of account transaction sync.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransactionsStatus {
    /// Indicates if the initial sync of transactions has been completed. For
    /// accounts with a large number of transactions, the initial sync may take
    /// a while to complete.
    #[serde(default)]
    pub initial_sync_completed: Option<bool>,
    /// All transactions up to this date (YYYY-MM-DD) have been successfully
    /// synced. Not the date of the last transaction.
    #[serde(default)]
    pub last_successful_sync: Option<String>,
    /// The date of the first transaction in the account known to SnapTrade.
    #[serde(default)]
    pub first_transaction_date: Option<String>,
}

/// Sync status for an investment connection account. Each property is
/// optional — an institution may not report sync status for every data type.
/// `orders` / `positions` / `balances` are the timestamp of the last
/// successful sync of that data type (null if never synced).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConnectionAccountSyncStatus {
    /// Transaction sync status.
    #[serde(default)]
    pub transactions: Option<TransactionsStatus>,
    /// Timestamp of the last successful orders sync, if any.
    #[serde(default)]
    pub orders: Option<String>,
    /// Timestamp of the last successful positions sync, if any.
    #[serde(default)]
    pub positions: Option<String>,
    /// Timestamp of the last successful balances sync, if any.
    #[serde(default)]
    pub balances: Option<String>,
}

/// Sync status for deposit and line-of-credit connection accounts (no orders
/// or positions — those account kinds don't place orders or hold positions).
pub type DepositAccountSyncStatus = ConnectionAccountSyncStatus;

/// Sync status for annuity contract accounts (balances only).
pub type AnnuityAccountSyncStatus = ConnectionAccountSyncStatus;

/// Sync status for mortgage connection accounts.
pub type MortgageAccountSyncStatus = ConnectionAccountSyncStatus;

/// Sync status for stock plan connection accounts (no orders).
pub type StockPlanAccountSyncStatus = ConnectionAccountSyncStatus;

/// Legacy sync status shape returned on the deprecated `/accounts` endpoints.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountSyncStatus {
    /// Transaction sync status.
    #[serde(default)]
    pub transactions: Option<TransactionsStatus>,
    /// Holdings sync status.
    #[serde(default)]
    pub holdings: Option<HoldingsStatus>,
}

/// Status of account holdings sync (legacy `/accounts` endpoints).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HoldingsStatus {
    /// Indicates if the initial sync of holdings has been completed.
    #[serde(default)]
    pub initial_sync_completed: Option<bool>,
    /// The last time holdings were successfully synced (ISO 8601).
    #[serde(default)]
    pub last_successful_sync: Option<String>,
    /// Indicates that the brokerage does not expose this account's holdings
    /// to SnapTrade, so the empty positions and balances reported for it do
    /// not mean the account is empty. When `true`, prefer the account's total
    /// value over the sum of its positions and cash.
    #[serde(default)]
    pub holdings_unavailable: Option<bool>,
}

// --- Legacy account shapes ------------------------------------------------

/// A single account at a brokerage (legacy `/accounts/{accountId}` shape).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Account {
    /// The account ID (UUID).
    pub id: String,
    /// The connection (brokerage authorization) this account belongs to.
    #[serde(rename = "brokerage_authorization")]
    pub brokerage_authorization: String,
    /// A display name for the account.
    #[serde(default)]
    pub name: Option<String>,
    /// The account number assigned by the brokerage, possibly masked.
    pub number: String,
    /// A stable, unique account identifier provided by the institution.
    #[serde(default)]
    pub institution_account_id: Option<String>,
    /// The name of the brokerage that holds the account.
    pub institution_name: String,
    /// When the account was created in SnapTrade (ISO 8601). Not the account
    /// opening date at the brokerage.
    pub created_date: String,
    /// When the account was funded (ISO 8601), where exposed.
    #[serde(default)]
    pub funding_date: Option<String>,
    /// When the account was opened at the brokerage (ISO 8601), where
    /// exposed.
    #[serde(default)]
    pub opening_date: Option<String>,
    /// Sync status between SnapTrade and the brokerage.
    pub sync_status: AccountSyncStatus,
    /// Balance information for the account.
    pub balance: AccountBalance,
    /// The account status: `open`, `closed`, `archived`, or null.
    #[serde(default)]
    pub status: Option<String>,
    /// The account type as provided by the brokerage.
    #[serde(default)]
    pub raw_type: Option<String>,
    /// The category of the account, normalized across institutions:
    /// `INVESTMENT`, `DEPOSIT`, `LOC`, `ANNUITY`, `MORTGAGE`, or null.
    #[serde(default)]
    pub account_category: Option<String>,
    /// The portfolio group ID, if any.
    #[serde(default)]
    pub portfolio_group: Option<String>,
    /// Whether the account is a paper (simulated) trading account.
    pub is_paper: bool,
}

/// Balance information for an account (legacy shape).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountBalance {
    /// Total market value of this account (cash, equity, fixed income, etc.),
    /// directly from the brokerage.
    #[serde(default)]
    pub total: Option<MoneyAmount>,
}

/// A minimal account reference.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountSimple {
    /// The account ID (UUID).
    pub id: String,
    /// A display name for the account.
    pub name: String,
    /// The account number.
    pub number: String,
    /// A stable, unique account identifier provided by the institution.
    #[serde(default)]
    pub institution_account_id: Option<String>,
    /// Sync status between SnapTrade and the brokerage.
    pub sync_status: AccountSyncStatus,
}

/// Accounts across all of a user's connections
/// (`AccountInformation_listAllUserAccounts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AllUserAccountsResponse {
    /// Accounts returned for the request.
    pub results: Vec<ConnectionAccount>,
}

// --- Balances v2 -----------------------------------------------------------

/// A currency amount as reported by the balances v2 endpoint. Amounts are
/// decimal strings to preserve precision.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurrencyAmount {
    /// The ISO-4217 currency code.
    pub currency: String,
    /// The amount, as a decimal string.
    pub amount: String,
}

/// What a buying-power figure may include.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuyingPowerBasis {
    /// Settled cash only. Spending it won't cause a good-faith violation.
    #[serde(rename = "settled")]
    Settled,
    /// May include proceeds from trades that haven't settled.
    #[serde(rename = "cash")]
    Cash,
    /// May include money borrowed on margin.
    #[serde(rename = "margin")]
    Margin,
}

/// A buying-power entry: how much the account can spend, per currency.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuyingPower {
    /// The ISO-4217 currency code.
    pub currency: String,
    /// The amount, as a decimal string.
    pub amount: String,
    /// What the amount may include. To avoid good-faith violations on cash
    /// accounts, only treat the amount as safe to spend when `basis` is
    /// [`Settled`](BuyingPowerBasis::Settled).
    pub basis: BuyingPowerBasis,
}

/// Margin information for an account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarginInfo {
    /// The margin debit the institution is charging interest on, one entry per
    /// currency owed, as positive amounts. An empty list means the account
    /// isn't borrowing.
    #[serde(default)]
    pub loan_balances: Option<Vec<CurrencyAmount>>,
}

/// Timestamp metadata describing when returned data was fetched from the
/// institution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataFreshness {
    /// The time the returned data was fetched from the institution (ISO
    /// 8601).
    pub as_of: String,
}

/// Account balances (v2 endpoint).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountBalancesV2Response {
    /// The account ID (UUID).
    #[serde(rename = "accountId")]
    pub account_id: String,
    /// Whether the account is a cash or margin account: `cash`, `margin`, or
    /// `unknown`.
    pub cash_or_margin: String,
    /// The account's net value.
    pub net_value: CurrencyAmount,
    /// Cash balances, one entry per currency held.
    pub cash: Vec<CurrencyAmount>,
    /// How much the account can spend on new purchases. Null when it can't be
    /// determined.
    #[serde(default)]
    pub buying_power: Option<Vec<BuyingPower>>,
    /// Margin information.
    #[serde(default)]
    pub margin: Option<MarginInfo>,
    /// When the returned data was fetched from the institution.
    pub data_freshness: DataFreshness,
}

// --- Positions ---------------------------------------------------------------

/// All positions in an account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AllAccountPositionsResponse {
    /// Positions returned for the request.
    pub results: Vec<AccountPosition>,
    /// When the returned data was fetched from the institution.
    pub data_freshness: DataFreshness,
}

/// A position in an account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountPosition {
    /// The instrument held.
    pub instrument: Instrument,
    /// The number of units held, as a decimal string.
    #[serde(default)]
    pub units: Option<String>,
    /// The current price, as a decimal string.
    #[serde(default)]
    pub price: Option<String>,
    /// The cost basis, as a decimal string.
    #[serde(default)]
    pub cost_basis: Option<String>,
    /// The position currency.
    #[serde(default)]
    pub currency: Option<String>,
    /// Whether the position is a cash equivalent.
    #[serde(default)]
    pub cash_equivalent: Option<bool>,
    /// Granted units (equity compensation).
    #[serde(default)]
    pub granted_units: Option<String>,
    /// Vested units (equity compensation).
    #[serde(default)]
    pub vested_units: Option<String>,
    /// The vesting schedule (equity compensation).
    #[serde(default)]
    pub vesting_schedule: Option<Vec<VestingScheduleEntry>>,
    /// Tax lots for the position.
    #[serde(default)]
    pub tax_lots: Option<Vec<TaxLot>>,
}

/// A tax lot within a position.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaxLot {
    /// The original purchase date (ISO 8601).
    #[serde(default)]
    pub original_purchase_date: Option<String>,
    /// The quantity, as a decimal string.
    #[serde(default)]
    pub quantity: Option<String>,
    /// The purchased price, as a decimal string.
    #[serde(default)]
    pub purchased_price: Option<String>,
    /// The cost basis, as a decimal string.
    #[serde(default)]
    pub cost_basis: Option<String>,
    /// The current value, as a decimal string.
    #[serde(default)]
    pub current_value: Option<String>,
    /// The position type.
    #[serde(default)]
    pub position_type: Option<String>,
    /// The lot ID.
    #[serde(default)]
    pub lot_id: Option<String>,
}

/// An entry in an equity-compensation vesting schedule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VestingScheduleEntry {
    /// The vesting date (YYYY-MM-DD).
    #[serde(default)]
    pub date: Option<String>,
    /// State of the tranche: `unvested`, `vested`, `exercisable`,
    /// `exercised`, `cancelled`, or `distributed`.
    #[serde(default)]
    pub status: Option<String>,
    /// Vested units, as a decimal string.
    #[serde(default)]
    pub vested_units: Option<String>,
    /// Unvested units, as a decimal string.
    #[serde(default)]
    pub unvested_units: Option<String>,
    /// The strike price, as a decimal string.
    #[serde(default)]
    pub strike_price: Option<String>,
    /// The expiration date (YYYY-MM-DD).
    #[serde(default)]
    pub expiration_date: Option<String>,
}

// --- Instruments ---------------------------------------------------------------

/// An instrument attached to a position, activity, or order leg.
///
/// The API discriminates on `kind`. `stock` and `option` instruments are
/// modeled as dedicated variants; every other kind (crypto, futures, funds,
/// equity compensation, ...) deserializes into [`Other`](Instrument::Other),
/// preserving the raw JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Instrument {
    Stock(StockInstrument),
    Option(OptionInstrument),
    /// Any instrument kind not individually modeled by this SDK version.
    Other(serde_json::Value),
}

account_kind!(StockInstrumentKind, "stock");

/// A stock instrument (`kind: "stock"`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StockInstrument {
    /// Always `stock`.
    pub kind: StockInstrumentKind,
    /// The instrument ID (UUID).
    pub id: String,
    /// The trading ticker symbol.
    pub symbol: String,
    /// The raw symbol (exchange suffix removed).
    #[serde(default)]
    pub raw_symbol: Option<String>,
    /// The currency in which the security is traded.
    #[serde(default)]
    pub currency: Option<String>,
    /// The exchange on which the security is listed.
    #[serde(default)]
    pub exchange: Option<String>,
}

/// An option instrument (`kind: "option"`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionInstrument {
    /// Always `option`.
    pub kind: OptionKind,
    /// The instrument ID (UUID).
    pub id: String,
    /// The OCC-format option symbol.
    pub symbol: String,
    /// `CALL` or `PUT`.
    pub option_type: String,
    /// The strike price, as a decimal string.
    pub strike_price: String,
    /// The expiration date (YYYY-MM-DD).
    pub expiration_date: String,
    /// The contract multiplier, as a decimal string.
    pub multiplier: String,
    /// The underlying instrument.
    pub underlying: serde_json::Value,
}

account_kind!(OptionKind, "option");

// --- Orders ---------------------------------------------------------------------

/// Orders placed on an account (v2 endpoint).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountOrdersV2Response {
    /// Orders returned for the request.
    pub orders: Vec<AccountOrderRecordV2>,
}

/// A single recent order record (v2 shape). Each record represents a single
/// order leg; multi-leg orders produce multiple records.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountOrderRecordV2 {
    /// The brokerage order ID.
    #[serde(default)]
    pub brokerage_order_id: Option<String>,
    /// The identifier linking all orders within a complex order group.
    #[serde(default)]
    pub brokerage_group_order_id: Option<String>,
    /// The role of this order within a complex order group: `TRIGGER`,
    /// `CONDITIONAL`, or `PEER`. Null for non-complex orders.
    #[serde(default)]
    pub order_role: Option<String>,
    /// The order status (best-effort mapping of brokerage statuses).
    #[serde(default)]
    pub status: Option<String>,
    /// The order type: `MARKET`, `LIMIT`, `STOP`, or `STOP_LIMIT`.
    #[serde(default)]
    pub order_type: Option<String>,
    /// The time in force, mapped where possible.
    #[serde(default)]
    pub time_in_force: Option<String>,
    /// When the order was placed (ISO 8601).
    #[serde(default)]
    pub time_placed: Option<String>,
    /// When the order was executed (ISO 8601).
    #[serde(default)]
    pub time_executed: Option<String>,
    /// The price currency.
    #[serde(default)]
    pub price_currency: Option<String>,
    /// Direction of the net order price: `CREDIT`, `DEBIT`, `EVEN`, or
    /// `UNKNOWN`.
    pub price_effect: String,
    /// The execution price, as a decimal string.
    #[serde(default)]
    pub execution_price: Option<String>,
    /// The limit price, as a decimal string.
    #[serde(default)]
    pub limit_price: Option<String>,
    /// The stop price, as a decimal string.
    #[serde(default)]
    pub stop_price: Option<String>,
    /// Trailing stop configuration, if any.
    #[serde(default)]
    pub trailing_stop: Option<TrailingStop>,
    /// The order legs.
    #[serde(default)]
    pub legs: Option<Vec<AccountOrderRecordLeg>>,
}

/// Trailing stop configuration on an order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrailingStop {
    /// The trailing stop amount.
    pub amount: String,
    /// `DOLLAR` or `PERCENT`.
    pub r#type: String,
}

/// A leg of an order record (v2 shape).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountOrderRecordLeg {
    /// The leg ID.
    #[serde(default)]
    pub leg_id: Option<String>,
    /// The leg's instrument.
    #[serde(default)]
    pub instrument: Option<AccountOrderRecordLegInstrument>,
    /// The side of the trade.
    #[serde(default)]
    pub action: Option<String>,
    /// The execution price, as a decimal string.
    #[serde(default)]
    pub execution_price: Option<String>,
    /// The total quantity, as a decimal string.
    #[serde(default)]
    pub total_quantity: Option<String>,
    /// The canceled quantity, as a decimal string.
    #[serde(default)]
    pub canceled_quantity: Option<String>,
    /// The filled quantity, as a decimal string.
    #[serde(default)]
    pub filled_quantity: Option<String>,
    /// The leg status.
    #[serde(default)]
    pub status: Option<String>,
}

/// The instrument of an order-record leg.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountOrderRecordLegInstrument {
    /// The trading ticker symbol.
    #[serde(default)]
    pub symbol: Option<String>,
    /// The instrument type: `EQUITY` or `OPTION`.
    #[serde(default)]
    pub asset_type: Option<String>,
}

/// All orders on an account, with data freshness.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AllAccountOrdersResponse {
    /// Orders returned for the request.
    pub results: Vec<AccountOrder>,
    /// When the returned orders data was fetched from the brokerage.
    pub data_freshness: DataFreshness,
}

/// A single order (v2 / all-orders shape). Single-leg orders have exactly one
/// entry in `legs`; multi-leg orders have one entry per leg.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountOrder {
    /// The brokerage order ID.
    pub brokerage_order_id: String,
    /// The order status.
    pub status: String,
    /// The order type configuration, discriminated on `kind`: `market`,
    /// `limit`, `stop`, `stop_limit`, `trailing_stop`,
    /// `trailing_stop_limit`, or `other`.
    pub order_type: serde_json::Value,
    /// How long the order remains active: `DAY`, `GTC`, `FOK`, `IOC`, `GTD`,
    /// `MOO`, `EHP`, `EHA`, or `OTHER`.
    pub time_in_force: String,
    /// The expiry date (ISO 8601), for good-til-date orders.
    #[serde(default)]
    pub expiry_date: Option<String>,
    /// The asset the order prices are denominated in.
    #[serde(default)]
    pub priced_in: Option<serde_json::Value>,
    /// Direction of the net order price: `CREDIT`, `DEBIT`, `EVEN`, `UNKNOWN`,
    /// or null for orders containing an outright futures leg.
    #[serde(default)]
    pub price_effect: Option<String>,
    /// The total quantity, as a decimal string.
    #[serde(default)]
    pub total_quantity: Option<String>,
    /// The filled quantity, as a decimal string.
    #[serde(default)]
    pub filled_quantity: Option<String>,
    /// The canceled quantity, as a decimal string.
    #[serde(default)]
    pub canceled_quantity: Option<String>,
    /// The open quantity, as a decimal string.
    #[serde(default)]
    pub open_quantity: Option<String>,
    /// The execution price, as a decimal string.
    #[serde(default)]
    pub execution_price: Option<String>,
    /// When the order was placed (ISO 8601).
    #[serde(default)]
    pub time_placed: Option<String>,
    /// When the order was last updated (ISO 8601).
    #[serde(default)]
    pub time_updated: Option<String>,
    /// When the order was executed (ISO 8601).
    #[serde(default)]
    pub time_executed: Option<String>,
    /// The complex-order group this order belongs to, if any.
    #[serde(default)]
    pub group: Option<AccountOrderGroup>,
    /// The order legs.
    pub legs: Vec<AccountOrderLeg>,
}

/// The complex-order group an order belongs to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountOrderGroup {
    /// The group ID.
    pub id: String,
    /// The role of this order within the group.
    #[serde(default)]
    pub role: Option<String>,
}

/// A leg of an [`AccountOrder`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountOrderLeg {
    /// The leg ID.
    #[serde(default)]
    pub leg_id: Option<String>,
    /// The leg's instrument.
    pub instrument: Instrument,
    /// The side of the trade.
    pub action: String,
    /// The total quantity, as a decimal string.
    #[serde(default)]
    pub total_quantity: Option<String>,
    /// The filled quantity, as a decimal string.
    #[serde(default)]
    pub filled_quantity: Option<String>,
    /// The canceled quantity, as a decimal string.
    #[serde(default)]
    pub canceled_quantity: Option<String>,
    /// The execution price, as a decimal string.
    #[serde(default)]
    pub execution_price: Option<String>,
    /// The leg status.
    #[serde(default)]
    pub status: Option<String>,
}

/// Orders executed within the last 24 hours (legacy endpoint).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecentOrdersResponse {
    /// Orders executed in the last 24 hours.
    #[serde(default)]
    pub orders: Option<Vec<AccountOrderRecord>>,
}

/// A single recent order record (legacy shape).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountOrderRecord {
    /// The brokerage order ID.
    #[serde(default)]
    pub brokerage_order_id: Option<String>,
    /// The identifier linking all orders within a complex order group.
    #[serde(default)]
    pub brokerage_group_order_id: Option<String>,
    /// The role of this order within a complex order group.
    #[serde(default)]
    pub order_role: Option<String>,
    /// The order status.
    #[serde(default)]
    pub status: Option<String>,
    /// The universal symbol, for equity-like orders.
    #[serde(default)]
    pub universal_symbol: Option<serde_json::Value>,
    /// The option symbol, for option orders.
    #[serde(default)]
    pub option_symbol: Option<serde_json::Value>,
    /// The quote universal symbol.
    #[serde(default)]
    pub quote_universal_symbol: Option<serde_json::Value>,
    /// The quote currency.
    #[serde(default)]
    pub quote_currency: Option<serde_json::Value>,
    /// The side of the trade.
    #[serde(default)]
    pub action: Option<String>,
    /// The total quantity, as a decimal string.
    #[serde(default)]
    pub total_quantity: Option<String>,
    /// The open quantity, as a decimal string.
    #[serde(default)]
    pub open_quantity: Option<String>,
    /// The canceled quantity, as a decimal string.
    #[serde(default)]
    pub canceled_quantity: Option<String>,
    /// The filled quantity, as a decimal string.
    #[serde(default)]
    pub filled_quantity: Option<String>,
    /// The execution price, as a decimal string.
    #[serde(default)]
    pub execution_price: Option<String>,
    /// The limit price, as a decimal string.
    #[serde(default)]
    pub limit_price: Option<String>,
    /// The stop price, as a decimal string.
    #[serde(default)]
    pub stop_price: Option<String>,
    /// Trailing stop configuration, if any.
    #[serde(default)]
    pub trailing_stop: Option<TrailingStop>,
    /// The order type.
    #[serde(default)]
    pub order_type: Option<String>,
    /// The time in force.
    #[serde(default)]
    pub time_in_force: Option<String>,
    /// When the order was placed (ISO 8601).
    #[serde(default)]
    pub time_placed: Option<String>,
    /// When the order was last updated (ISO 8601).
    #[serde(default)]
    pub time_updated: Option<String>,
    /// When the order was executed (ISO 8601).
    #[serde(default)]
    pub time_executed: Option<String>,
    /// The expiry date (ISO 8601).
    #[serde(default)]
    pub expiry_date: Option<String>,
    /// The brokerage symbol.
    #[serde(default)]
    pub symbol: Option<String>,
    /// Child brokerage order IDs.
    #[serde(default)]
    pub child_brokerage_order_ids: Option<serde_json::Value>,
}

// --- Activities and transactions ------------------------------------------------

/// A page of account transactions.
///
/// The `pagination` field is present in the schema but the API returns `null`
/// for it; it is modeled as optional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountTransactionsResponse {
    /// Matching transactions in descending date order.
    pub data: Vec<Activity>,
    /// Pagination metadata. Returned as `null` today.
    #[serde(default)]
    pub pagination: Option<PaginationDetails>,
}

/// A recorded transaction in a brokerage account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Activity {
    /// A stable and unique transaction ID when available.
    #[serde(default)]
    pub transaction_id: Option<String>,
    /// The transaction type (e.g. `BUY`, `SELL`, `DIVIDEND`, `FEE`). SnapTrade
    /// maps brokerage transaction types to a common set of values on a best
    /// effort basis.
    pub r#type: String,
    /// The transaction date (ISO 8601).
    pub date: String,
    /// A human-readable description.
    #[serde(default)]
    pub description: Option<String>,
    /// The instrument involved, if any.
    #[serde(default)]
    pub instrument: Option<Instrument>,
    /// The asset the transaction prices are denominated in.
    #[serde(default)]
    pub priced_in: Option<serde_json::Value>,
    /// The transaction amount, as a decimal string.
    pub amount: String,
    /// The price, as a decimal string.
    #[serde(default)]
    pub price: Option<String>,
    /// The number of units, as a decimal string.
    pub units: String,
    /// The fee, as a decimal string.
    pub fee: String,
    /// The FX rate, as a decimal string.
    #[serde(default)]
    pub fx_rate: Option<String>,
}

/// A page of universal activity (transactions normalized across accounts).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaginatedUniversalActivity {
    /// Activity returned for the request.
    #[serde(default)]
    pub data: Vec<AccountUniversalActivity>,
    /// Pagination metadata.
    #[serde(default)]
    pub pagination: Option<PaginationDetails>,
}

/// A normalized transaction across a user's accounts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountUniversalActivity {
    /// The instrument involved, if any.
    #[serde(default)]
    pub instrument: Option<Instrument>,
    /// The transaction ID. Note: this ID can change if the transaction is
    /// deleted and re-added (rare).
    #[serde(default)]
    pub id: Option<String>,
    /// The symbol, if any.
    #[serde(default)]
    pub symbol: Option<serde_json::Value>,
    /// The currency universal symbol, if any.
    #[serde(default)]
    pub currency_universal_symbol: Option<serde_json::Value>,
    /// The option symbol, if any.
    #[serde(default)]
    pub option_symbol: Option<serde_json::Value>,
    /// The price.
    #[serde(default)]
    pub price: Option<f64>,
    /// The number of units.
    #[serde(default)]
    pub units: Option<f64>,
    /// The amount.
    #[serde(default)]
    pub amount: Option<f64>,
    /// The currency.
    #[serde(default)]
    pub currency: Option<serde_json::Value>,
    /// The transaction type.
    #[serde(default)]
    pub r#type: Option<String>,
}

// --- Account value history -----------------------------------------------------------

/// Estimated account values over time. Best used for charting trends rather
/// than as a complete or exact record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountValueHistoryResponse {
    /// Estimated account values over time.
    #[serde(default)]
    pub history: Vec<AccountValueHistoryItem>,
    /// The ISO-4217 currency code for the account values.
    #[serde(default)]
    pub currency: Option<String>,
}

/// The estimated account value at a specific point in time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountValueHistoryItem {
    /// The date (YYYY-MM-DD).
    #[serde(default)]
    pub date: Option<String>,
    /// The estimated total market value, as a decimal string.
    #[serde(default)]
    pub total_value: Option<String>,
}

// --- Legacy holdings ------------------------------------------------------------------

/// Account holdings (legacy `/accounts/{accountId}/holdings` shape).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccountHoldings {
    /// The account.
    #[serde(default)]
    pub account: Option<serde_json::Value>,
    /// Cash balances, one entry per currency.
    #[serde(default)]
    pub balances: Option<Vec<Balance>>,
    /// Stock/ETF/crypto/mutual fund positions.
    #[serde(default)]
    pub positions: Option<Vec<Position>>,
    /// The account's total value.
    #[serde(default)]
    pub total_value: Option<serde_json::Value>,
}

/// A cash balance in an account (legacy holdings shape).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Balance {
    /// The currency.
    #[serde(default)]
    pub currency: Option<serde_json::Value>,
    /// The cash amount.
    #[serde(default)]
    pub cash: Option<f64>,
    /// The buying power.
    #[serde(default)]
    pub buying_power: Option<f64>,
}

/// A position (legacy holdings shape).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Position {
    /// The position's symbol information.
    #[serde(default)]
    pub symbol: Option<serde_json::Value>,
    /// The number of units.
    #[serde(default)]
    pub units: Option<f64>,
    /// The current price.
    #[serde(default)]
    pub price: Option<f64>,
    /// The open P&L.
    #[serde(default)]
    pub open_pnl: Option<f64>,
    /// The average purchase price.
    #[serde(default)]
    pub average_purchase_price: Option<f64>,
    /// Deprecated: use `units` for both fractional and integer units.
    #[serde(default)]
    pub fractional_units: Option<f64>,
    /// The position currency.
    #[serde(default)]
    pub currency: Option<serde_json::Value>,
    /// Whether the position is a cash equivalent.
    #[serde(default)]
    pub cash_equivalent: Option<bool>,
    /// Tax lots for the position.
    #[serde(default)]
    pub tax_lots: Option<Vec<TaxLot>>,
}