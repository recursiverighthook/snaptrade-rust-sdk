//! The async SnapTrade client and its request-execution pipeline.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::api::{
    AccountInformationApi, ApiStatusApi, AuthenticationApi, ConnectionsApi, ManagementApi,
    ReferenceDataApi, TradingApi,
};
use crate::auth::{Auth, Credentials, UserRequirement};
use crate::error::{self, Error, Result};
use crate::query::QueryBuilder;
use crate::sign;

/// Default base URL of the SnapTrade production API.
pub const DEFAULT_BASE_URL: &str = "https://api.snaptrade.com";

/// An async client for the SnapTrade API.
///
/// Construct one with [`SnaptradeClient::builder`]:
///
/// ```no_run
/// # async fn docs() -> Result<(), snaptrade::Error> {
/// use snaptrade::SnaptradeClient;
///
/// let client = SnaptradeClient::builder()
///     .commercial_api_key("CLIENT_ID", "CONSUMER_KEY")
///     .build()?;
///
/// let status = client.api_status.check().await?;
/// # Ok(())
/// # }
/// ```
///
/// All API groups are available as public fields: [`api_status`],
/// [`authentication`], [`connections`], [`account_information`], [`trading`],
/// [`reference_data`], and [`management`].
///
/// [`api_status`]: SnaptradeClient::api_status
/// [`authentication`]: SnaptradeClient::authentication
/// [`connections`]: SnaptradeClient::connections
/// [`account_information`]: SnaptradeClient::account_information
/// [`trading`]: SnaptradeClient::trading
/// [`reference_data`]: SnaptradeClient::reference_data
/// [`management`]: SnaptradeClient::management
#[derive(Clone)]
pub struct SnaptradeClient {
    inner: Arc<Inner>,
    /// Check whether the API is operational and verify timestamps.
    pub api_status: ApiStatusApi,
    /// Register and authenticate users with SnapTrade.
    pub authentication: AuthenticationApi,
    /// Retrieve and manage user connections.
    pub connections: ConnectionsApi,
    /// Retrieve account information such as positions and balances.
    pub account_information: AccountInformationApi,
    /// Manage orders on user accounts.
    pub trading: TradingApi,
    /// Retrieve reference data: brokerages, institutions, symbols, exchanges.
    pub reference_data: ReferenceDataApi,
    /// Retrieve usage information about your SnapTrade Client ID.
    pub management: ManagementApi,
}

/// Shared state behind every API group.
#[derive(Debug)]
pub(crate) struct Inner {
    http: reqwest::Client,
    auth: Auth,
    base_url: String,
    user_agent: String,
}

impl Inner {
    fn new(http: reqwest::Client, auth: Auth, base_url: String, user_agent: String) -> Self {
        Self {
            http,
            auth,
            base_url,
            user_agent,
        }
    }

    /// Executes an API-key or OAuth-authenticated request and returns the
    /// parsed JSON response body.
    ///
    /// The full pipeline:
    /// 1. Build the query string: auth parameters first (`clientId`,
    ///    `timestamp`, and optionally `userId` / `userSecret`), then
    ///    operation-specific parameters, in insertion order.
    /// 2. Serialize the request body into canonical JSON (sorted keys) — the
    ///    same bytes go on the wire and into the signature.
    /// 3. For API-key modes, compute the HMAC-SHA256 `Signature` header over
    ///    the canonicalized `{content, path, query}` payload.
    /// 4. Send, then map non-2xx responses to [`Error::Api`].
    pub(crate) async fn send(
        &self,
        method: reqwest::Method,
        path: &str,
        query: QueryBuilder,
        body: Option<&Value>,
        user_requirement: UserRequirement,
        user: Option<&crate::auth::UserScope>,
    ) -> Result<Value> {
        // 1. Auth query parameters (API-key modes only). These come first in
        //    the query string, before any operation-specific parameters.
        let mut auth_query = QueryBuilder::new();
        let consumer_key = self.auth.consumer_key();
        if let Some(client_id) = self.auth.client_id() {
            auth_query.push("clientId", client_id);
            auth_query.push("timestamp", &unix_timestamp().to_string());
            // User credentials are only ever sent under Commercial API key
            // authentication; Personal API key mode and OAuth ignore them.
            if matches!(self.auth, Auth::CommercialApiKey(_)) {
                match user_requirement {
                    UserRequirement::None => {}
                    UserRequirement::UserId => {
                        let scope = user.ok_or(Error::MissingUserCredentials)?;
                        auth_query.push("userId", &scope.user_id);
                    }
                    UserRequirement::IdAndSecret => {
                        let scope = user.ok_or(Error::MissingUserCredentials)?;
                        let secret = scope.user_secret().ok_or(Error::MissingUserSecret)?;
                        auth_query.push("userId", &scope.user_id);
                        auth_query.push("userSecret", secret);
                    }
                }
            }
        }
        debug_assert!(consumer_key.is_none() == !self.auth.signs());

        // Operation parameters follow the auth parameters.
        let mut full_query = QueryBuilder::new();
        full_query.push_all(auth_query);
        full_query.push_all(query);

        // 2. Canonical body bytes (sorted keys, compact).
        let body_bytes: Option<Vec<u8>> = body.map(sign::canonical_body_bytes);
        let query_string = full_query.build();

        // 3. Build the URL. The query string is appended verbatim so that the
        //    bytes we sign are the bytes we send.
        let mut url = String::with_capacity(self.base_url.len() + path.len() + query_string.len() + 1);
        url.push_str(&self.base_url);
        url.push_str(path);
        if !query_string.is_empty() {
            url.push('?');
            url.push_str(&query_string);
        }

        let mut request = self
            .http
            .request(method, &url)
            .header("User-Agent", &self.user_agent)
            .header("Accept", "application/json");

        if let Some(bytes) = &body_bytes {
            request = request
                .header("Content-Type", "application/json")
                .body(bytes.clone());
        }

        // 4. Signature header for API-key modes.
        if let Some(key) = consumer_key {
            let signature = sign::compute_signature(
                key,
                path,
                &query_string,
                body,
            );
            request = request.header("Signature", signature);
        } else if let Auth::OAuthBearer { access_token } = &self.auth {
            request = request.bearer_auth(access_token);
        }

        let response = request.send().await.map_err(|e| {
            // Redact sensitive query parameters from transport error messages.
            let message = match e.url() {
                Some(url) => e.to_string().replace(url.as_str(), &error::redact_url(url.as_str())),
                None => e.to_string(),
            };
            Error::Transport(message)
        })?;

        let status = response.status();
        let bytes = response.bytes().await.map_err(|e| {
            let message = match e.url() {
                Some(url) => e.to_string().replace(url.as_str(), &error::redact_url(url.as_str())),
                None => e.to_string(),
            };
            Error::Transport(message)
        })?;

        if !status.is_success() {
            let parsed = serde_json::from_slice::<Value>(&bytes).ok();
            let text = if parsed.is_some() {
                None
            } else {
                Some(String::from_utf8_lossy(&bytes).into_owned())
            };
            return Err(Error::Api {
                status,
                body: parsed,
                text,
            });
        }

        if bytes.is_empty() {
            return Ok(Value::Null);
        }
        Ok(serde_json::from_slice::<Value>(&bytes)?)
    }
}

/// Builds a [`SnaptradeClient`].
///
/// Exactly one authentication mode must be selected:
/// [`commercial_api_key`](SnaptradeClientBuilder::commercial_api_key),
/// [`personal_api_key`](SnaptradeClientBuilder::personal_api_key), or
/// [`oauth_token`](SnaptradeClientBuilder::oauth_token).
#[derive(Debug, Default)]
pub struct SnaptradeClientBuilder {
    auth: Option<Auth>,
    base_url: Option<String>,
    user_agent: Option<String>,
    timeout: Option<std::time::Duration>,
}

impl SnaptradeClientBuilder {
    /// Authenticate with a Commercial API key.
    ///
    /// User-scoped operations additionally require a [`UserScope`](crate::auth::UserScope)
    /// (user id and user secret) per call.
    pub fn commercial_api_key(mut self, client_id: impl Into<String>, consumer_key: impl Into<String>) -> Self {
        self.auth = Some(Auth::CommercialApiKey(Credentials {
            client_id: client_id.into(),
            consumer_key: consumer_key.into(),
        }));
        self
    }

    /// Authenticate with a Personal API key.
    ///
    /// The key identifies your single SnapTrade account; no user credentials
    /// are sent on any operation.
    pub fn personal_api_key(mut self, client_id: impl Into<String>, consumer_key: impl Into<String>) -> Self {
        self.auth = Some(Auth::PersonalApiKey(Credentials {
            client_id: client_id.into(),
            consumer_key: consumer_key.into(),
        }));
        self
    }

    /// Authenticate with an OAuth access token.
    ///
    /// Requests carry only an `Authorization: Bearer` header — no signing and
    /// no user credentials. Tokens expire; refresh them out-of-band and
    /// rebuild the client (or use the OAuth helpers, planned) when they do.
    pub fn oauth_token(mut self, access_token: impl Into<String>) -> Self {
        self.auth = Some(Auth::OAuthBearer {
            access_token: access_token.into(),
        });
        self
    }

    /// Override the API base URL (default: `https://api.snaptrade.com`).
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Override the `User-Agent` header sent with every request.
    pub fn user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = Some(user_agent.into());
        self
    }

    /// Set a timeout for the entire request/response exchange.
    ///
    /// Disabled by default; brokerage-backed endpoints can be slow, so the
    /// SDK does not impose one. Consider setting a generous timeout (60s+)
    /// for trading operations.
    pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Builds the client.
    ///
    /// Returns [`Error::Config`] if no authentication mode was selected.
    pub fn build(self) -> Result<SnaptradeClient> {
        let auth = self
            .auth
            .ok_or_else(|| Error::Config("no authentication mode selected; call commercial_api_key, personal_api_key, or oauth_token".into()))?;
        let base_url = self
            .base_url
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_string());
        let base_url = base_url.trim_end_matches('/').to_string();
        let user_agent = self.user_agent.unwrap_or_else(|| {
            format!("snaptrade-rust-sdk/{}", env!("CARGO_PKG_VERSION"))
        });

        let mut http = reqwest::Client::builder()
            .user_agent(user_agent.clone());
        if let Some(timeout) = self.timeout {
            http = http.timeout(timeout);
        }
        let http = http.build().map_err(|e| Error::Config(format!("failed to build HTTP client: {e}")))?;

        let inner = Arc::new(Inner::new(http, auth, base_url, user_agent));
        Ok(SnaptradeClient {
            inner: inner.clone(),
            api_status: ApiStatusApi::new(inner.clone()),
            authentication: AuthenticationApi::new(inner.clone()),
            connections: ConnectionsApi::new(inner.clone()),
            account_information: AccountInformationApi::new(inner.clone()),
            trading: TradingApi::new(inner.clone()),
            reference_data: ReferenceDataApi::new(inner.clone()),
            management: ManagementApi::new(inner.clone()),
        })
    }
}

impl SnaptradeClient {
    /// Returns a new builder.
    pub fn builder() -> SnaptradeClientBuilder {
        SnaptradeClientBuilder::default()
    }

    /// The authentication mode in use (without exposing secrets).
    pub fn auth_mode(&self) -> AuthModeName {
        match &self.inner.auth {
            Auth::CommercialApiKey(_) => AuthModeName::CommercialApiKey,
            Auth::PersonalApiKey(_) => AuthModeName::PersonalApiKey,
            Auth::OAuthBearer { .. } => AuthModeName::OAuth,
        }
    }
}

/// The name of the authentication mode a client uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthModeName {
    CommercialApiKey,
    PersonalApiKey,
    OAuth,
}

impl std::fmt::Display for AuthModeName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthModeName::CommercialApiKey => f.write_str("commercial_api_key"),
            AuthModeName::PersonalApiKey => f.write_str("personal_api_key"),
            AuthModeName::OAuth => f.write_str("oauth"),
        }
    }
}

fn unix_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Percent-encodes a single path segment for interpolation into a request
/// path. The encoded form is what gets signed, so both must use this helper.
pub(crate) fn encode_path_segment(segment: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(segment.len());
    for byte in segment.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(*byte as char)
            }
            _ => {
                out.push('%');
                out.push(HEX[(byte >> 4) as usize] as char);
                out.push(HEX[(byte & 0xf) as usize] as char);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_path_segments() {
        assert_eq!(encode_path_segment("plain-id"), "plain-id");
        assert_eq!(encode_path_segment("a b/c"), "a%20b%2Fc");
    }
}