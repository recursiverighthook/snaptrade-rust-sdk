//! Error types for the SnapTrade SDK.

use serde_json::Value;

/// Result alias used throughout the SDK.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors returned by the SnapTrade SDK.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The API returned a non-success HTTP status.
    ///
    /// The response body (when it is valid JSON) is available via [`Error::body`],
    /// and the common error fields (`detail`, `error`, `default_detail`, `code`)
    /// are exposed through the accessor methods on this error type.
    #[error("SnapTrade API error: HTTP {status}")]
    Api {
        status: reqwest::StatusCode,
        body: Option<Value>,
        /// The response body rendered as text when it was not valid JSON.
        text: Option<String>,
    },

    /// A transport-level failure (connection, timeout, TLS, redirect, ...).
    ///
    /// Sensitive query parameters (`clientId`, `timestamp`, `userId`,
    /// `userSecret`) are redacted from the message.
    #[error("{0}")]
    Transport(String),

    /// The operation requires user credentials (commercial API key auth) but
    /// none were provided.
    #[error("this operation requires a user id and user secret when using Commercial API key authentication")]
    MissingUserCredentials,

    /// The operation requires a user secret but only a user id was provided.
    #[error("this operation requires a user secret when using Commercial API key authentication")]
    MissingUserSecret,

    /// Response body could not be deserialized into the expected type.
    #[error("failed to deserialize SnapTrade response: {0}")]
    Deserialize(#[from] serde_json::Error),

    /// The SDK was misconfigured (e.g. missing credentials required by the
    /// selected authentication mode).
    #[error("invalid configuration: {0}")]
    Config(String),
}

impl Error {
    /// The HTTP status returned by the API, if this is an [`Error::Api`].
    pub fn status(&self) -> Option<reqwest::StatusCode> {
        match self {
            Error::Api { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// Whether the API rejected the request with HTTP 429 (rate limited).
    pub fn is_rate_limited(&self) -> bool {
        self.status() == Some(reqwest::StatusCode::TOO_MANY_REQUESTS)
    }

    /// Whether the API rejected the request with HTTP 401 (failed
    /// authentication).
    pub fn is_unauthorized(&self) -> bool {
        self.status() == Some(reqwest::StatusCode::UNAUTHORIZED)
    }

    /// The raw JSON response body for [`Error::Api`], if any.
    pub fn body(&self) -> Option<&Value> {
        match self {
            Error::Api { body, .. } => body.as_ref(),
            _ => None,
        }
    }

    /// The human-readable error message reported by the API.
    ///
    /// SnapTrade error payloads use several shapes depending on the endpoint:
    /// `detail`, `error`, or `default_detail`. This method returns the first
    /// one that is present as a string.
    pub fn message(&self) -> Option<&str> {
        let body = self.body()?;
        for key in ["detail", "error", "default_detail"] {
            if let Some(Value::String(s)) = body.get(key) {
                return Some(s);
        }
        }
        None
    }

    /// The numeric or string error code reported by the API, if any.
    ///
    /// SnapTrade error payloads use `code` or `default_code` depending on the
    /// endpoint.
    pub fn code(&self) -> Option<&Value> {
        let body = self.body()?;
        body.get("code").or_else(|| body.get("default_code"))
    }
}

/// Query parameter names whose values must never appear in error output.
const SENSITIVE_QUERY_PARAMS: [&str; 4] = ["clientId", "timestamp", "userId", "userSecret"];

/// Redacts sensitive query parameter values from a URL string.
///
/// Mirrors the behavior of the official SDKs: error messages should not leak
/// credentials. Returns `input` unchanged if it cannot be parsed as a URL with
/// a query string.
pub(crate) fn redact_url(url: &str) -> String {
    let Some(qpos) = url.find('?') else {
        return url.to_string();
    };
    let (base, query_with_q) = url.split_at(qpos);
    let query = &query_with_q[1..]; // skip the '?'
    let mut out = String::with_capacity(url.len());
    out.push_str(base);
    out.push('?');
    for (i, pair) in query.split('&').enumerate() {
        if i > 0 {
            out.push('&');
        }
        match pair.split_once('=') {
            Some((key, _)) if SENSITIVE_QUERY_PARAMS.contains(&key) => {
                out.push_str(key);
                out.push_str("=[REDACTED]");
            }
            _ => out.push_str(pair),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_sensitive_query_params() {
        let url = "https://api.snaptrade.com/symbols?clientId=abc&timestamp=123&userId=u&userSecret=s&substring=AAPL";
        let redacted = redact_url(url);
        assert!(redacted.contains("clientId=[REDACTED]"));
        assert!(redacted.contains("timestamp=[REDACTED]"));
        assert!(redacted.contains("userId=[REDACTED]"));
        assert!(redacted.contains("userSecret=[REDACTED]"));
        assert!(redacted.contains("substring=AAPL"));
    }

    #[test]
    fn message_reads_detail_error_and_default_detail() {
        let err = Error::Api {
            status: reqwest::StatusCode::BAD_REQUEST,
            body: Some(serde_json::json!({"default_detail": "Unable to verify data sent"})),
            text: None,
        };
        assert_eq!(err.message(), Some("Unable to verify data sent"));
    }
}