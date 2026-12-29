//! A community Rust SDK for the [SnapTrade](https://snaptrade.com) brokerage
//! API.
//!
//! # Quick start
//!
//! ```no_run
//! use snaptrade::{SnaptradeClient, auth::UserScope};
//!
//! # async fn docs() -> Result<(), snaptrade::Error> {
//! // Commercial API key: your app registers a SnapTrade user per end user.
//! let client = SnaptradeClient::builder()
//!     .commercial_api_key("YOUR_CLIENT_ID", "YOUR_CONSUMER_KEY")
//!     .build()?;
//!
//! let user = UserScope::new("my-user-id", "my-user-secret");
//! let accounts = client.account_information.list_all_user_accounts(&user).await?;
//! for account in accounts.results {
//!     println!("{} ({})", account.kind_str(), account.account_id());
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```no_run
//! use snaptrade::SnaptradeClient;
//!
//! # async fn docs() -> Result<(), snaptrade::Error> {
//! // Personal API key: the key itself is the user context; no user
//! // credentials are sent on any operation.
//! let client = SnaptradeClient::builder()
//!     .personal_api_key("YOUR_CLIENT_ID", "YOUR_CONSUMER_KEY")
//!     .build()?;
//!
//! let status = client.api_status.check().await?;
//! # Ok(())
//! # }
//! ```
//!
//! # Authentication
//!
//! SnapTrade supports three modes; pick exactly one on the builder:
//!
//! * **Commercial API key** — you register a SnapTrade user per end user with
//!   [`AuthenticationApi::register_user`](crate::api::AuthenticationApi::register_user); user-scoped operations take a
//!   [`UserScope`](crate::auth::UserScope).
//! * **Personal API key** — the key *is* the user; [`UserScope`](crate::auth::UserScope) arguments are
//!   ignored and never sent.
//! * **OAuth Bearer** — requests carry only an `Authorization: Bearer` header.
//!
//! Request signing (HMAC-SHA256 over a canonicalized
//! `{content, path, query}` payload) is built in and applied
//! automatically for API-key modes; you never sign anything yourself.
//!
//! # Blocking applications
//!
//! Enable the `blocking` feature and use
//! [`BlockingClient`](crate::blocking::BlockingClient) for a synchronous
//! facade over the async core.

pub mod api;
pub mod auth;
pub mod client;
pub mod error;
pub mod models;

mod query;
mod sign;

#[cfg(feature = "blocking")]
pub mod blocking;

pub use client::{AuthModeName, SnaptradeClient, SnaptradeClientBuilder};
pub use error::{Error, Result};
pub use models::*;

/// The crate version, reported in the default `User-Agent`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
