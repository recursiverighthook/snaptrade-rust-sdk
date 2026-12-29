//! API groups, one module per OpenAPI tag.
//!
//! Each group is a field on [`SnaptradeClient`](crate::SnaptradeClient).

mod account_information;
mod api_status;
mod authentication;
mod connections;
mod management;
mod reference_data;
mod trading;

pub use account_information::AccountInformationApi;
pub use api_status::ApiStatusApi;
pub use authentication::AuthenticationApi;
pub use connections::ConnectionsApi;
pub use management::ManagementApi;
pub use reference_data::ReferenceDataApi;
pub use trading::TradingApi;
