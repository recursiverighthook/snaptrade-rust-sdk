//! Request and response types for the SnapTrade API.
//!
//! Field names follow Rust conventions (`snake_case`); wire names that differ
//! (the API mixes `camelCase` and `snake_case`) are handled with serde
//! attributes so callers never see them.
//!
//! All types are re-exported at the crate root (`snaptrade::...`).

pub mod accounts;
pub mod auth;
pub mod common;
pub mod connections;
pub mod management;
pub mod reference_data;
pub mod trading;

pub use accounts::*;
pub use auth::*;
pub use common::*;
pub use connections::*;
pub use management::*;
pub use reference_data::*;
pub use trading::*;
