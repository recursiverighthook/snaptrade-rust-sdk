//! Authentication modes and user credentials.
//!
//! SnapTrade supports three authentication modes:
//!
//! * **Commercial API key** — your app registers a SnapTrade user per end
//!   user. Requests are signed with the `consumerKey`, and user-scoped
//!   operations additionally send `userId` / `userSecret`.
//! * **Personal API key** — the API key *is* the user context. Requests are
//!   signed the same way, but no `userId` / `userSecret` is sent.
//! * **OAuth** — requests carry an `Authorization: Bearer` token only; no
//!   signing and no user credentials. See the `oauth` module (planned) for
//!   building the authorization flow.

use std::fmt;

/// Credentials for API-key authentication (commercial or personal).
#[derive(Clone)]
pub struct Credentials {
    /// The SnapTrade Client ID, sent as the `clientId` query parameter.
    pub client_id: String,
    /// The consumer key used as the HMAC secret for request signing.
    ///
    /// Kept out of [`fmt::Debug`] output so it cannot leak into logs.
    pub consumer_key: String,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("client_id", &self.client_id)
            .field("consumer_key", &"[REDACTED]")
            .finish()
    }
}

/// Identifies a SnapTrade user for user-scoped operations.
///
/// Required when authenticating with a Commercial API key; ignored (and never
/// sent on the wire) when authenticating with a Personal API key or OAuth.
#[derive(Clone, Default)]
pub struct UserScope {
    /// The SnapTrade user ID. Chosen by the integrating application; it must
    /// be unique per user and immutable for that user.
    pub user_id: String,
    /// The SnapTrade user secret, returned once at user registration.
    ///
    /// Only some operations require it (e.g. user deletion requires only the
    /// user id). Kept out of [`fmt::Debug`] output.
    pub user_secret: Option<String>,
}

impl UserScope {
    /// Creates a scope with both a user id and user secret.
    pub fn new(user_id: impl Into<String>, user_secret: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
            user_secret: Some(user_secret.into()),
        }
    }

    /// Creates a scope with only a user id, for operations that do not
    /// require the secret.
    pub fn id_only(user_id: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
            user_secret: None,
        }
    }

    /// The user secret, if present.
    pub fn user_secret(&self) -> Option<&str> {
        self.user_secret.as_deref()
    }
}

impl fmt::Debug for UserScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserScope")
            .field("user_id", &self.user_id)
            .field("user_secret", &self.user_secret.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}

/// The authentication mode a client uses to sign (or bearer) its requests.
#[derive(Clone)]
pub enum Auth {
    /// Commercial API key: signed requests carrying `clientId`, `timestamp`,
    /// and (for user-scoped operations) `userId` / `userSecret`.
    CommercialApiKey(Credentials),
    /// Personal API key: signed requests carrying `clientId` and `timestamp`
    /// only. The key identifies the single SnapTrade user.
    PersonalApiKey(Credentials),
    /// OAuth: an `Authorization: Bearer` token, no signing, no user
    /// credentials.
    OAuthBearer { access_token: String },
}

impl Auth {
    /// The consumer key used for request signing, if this is an API-key mode.
    pub(crate) fn consumer_key(&self) -> Option<&str> {
        match self {
            Auth::CommercialApiKey(c) | Auth::PersonalApiKey(c) => Some(&c.consumer_key),
            Auth::OAuthBearer { .. } => None,
        }
    }

    /// The client id sent as a query parameter, if this is an API-key mode.
    pub(crate) fn client_id(&self) -> Option<&str> {
        match self {
            Auth::CommercialApiKey(c) | Auth::PersonalApiKey(c) => Some(&c.client_id),
            Auth::OAuthBearer { .. } => None,
        }
    }

    /// Whether this mode signs requests with an HMAC `Signature` header.
    pub(crate) fn signs(&self) -> bool {
        !matches!(self, Auth::OAuthBearer { .. })
    }
}

impl fmt::Debug for Auth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Auth::CommercialApiKey(_) => f.write_str("Auth::CommercialApiKey"),
            Auth::PersonalApiKey(_) => f.write_str("Auth::PersonalApiKey"),
            Auth::OAuthBearer { .. } => f.write_str("Auth::OAuthBearer"),
        }
    }
}

/// How much user identity an operation requires when authenticating with a
/// Commercial API key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UserRequirement {
    /// The operation has no user dimension (e.g. listing users, partner info).
    None,
    /// The operation requires `userId` (e.g. deleting a user).
    UserId,
    /// The operation requires both `userId` and `userSecret`.
    IdAndSecret,
}