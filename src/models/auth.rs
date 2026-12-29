//! Authentication-related types: user registration, secrets, and the
//! Connection Portal login response.

use serde::{Deserialize, Serialize};

use super::common::ConnectionType;

/// A SnapTrade user's id and secret, returned when a user is registered or
/// when a user secret is rotated.
///
/// The user secret is generated once — store it securely. If it is lost you
/// must rotate it (which invalidates the old one) or delete and recreate the
/// user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserIDAndSecret {
    /// The SnapTrade user ID. Echoes the id you registered with, or the id
    /// whose secret was rotated.
    #[serde(rename = "userId")]
    pub user_id: String,
    /// The user's secret. Required (as a query parameter) on most
    /// user-scoped operations when using Commercial API key authentication.
    #[serde(rename = "userSecret")]
    pub user_secret: String,
}

/// The request body for registering a SnapTrade user
/// (`POST /snapTrade/registerUser`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapTradeRegisterUserRequestBody {
    /// The SnapTrade user ID. Must be unique per user and immutable for that
    /// user; choose something stable (e.g. your internal user id).
    #[serde(rename = "userId")]
    pub user_id: String,
}

/// The list of registered SnapTrade user IDs.
///
/// `Authentication_listSnapTradeUsers` is not paginated.
pub type UserList = Vec<String>;

/// Confirmation that a user was queued for deletion.
///
/// User deletion is asynchronous: a `USER_DELETED` webhook is sent once the
/// deletion completes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeleteUserResponse {
    /// Always `deleted` when a user is queued for deletion.
    #[serde(default)]
    pub status: Option<String>,
    /// Human-friendly message about the deletion status.
    #[serde(default)]
    pub detail: Option<String>,
    /// The user that was queued for deletion.
    #[serde(rename = "userId", default)]
    pub user_id: Option<String>,
}

/// Request body for generating a Connection Portal URL
/// (`Authentication_loginSnapTradeUser`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LoginUserRequest {
    /// Slug of the brokerage to connect the user to directly, skipping the
    /// portal's brokerage picker. See
    /// <https://support.snaptrade.com/brokerages> for supported slugs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub broker: Option<String>,

    /// When `true`, the user is redirected back to the partner's site instead
    /// of the connection portal. Ignored when the portal is loaded in an
    /// iframe.
    #[serde(rename = "immediateRedirect", default, skip_serializing_if = "Option::is_none")]
    pub immediate_redirect: Option<bool>,

    /// URL to redirect the user to after they connect their brokerage account.
    /// Ignored when the portal is loaded in an iframe.
    #[serde(rename = "customRedirect", default, skip_serializing_if = "Option::is_none")]
    pub custom_redirect: Option<String>,

    /// The UUID of the connection to reconnect. Leave empty unless reconnecting
    /// a disabled connection. See
    /// <https://docs.snaptrade.com/docs/fix-broken-connections>.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reconnect: Option<String>,

    /// Connection permissions (default: `read`).
    #[serde(rename = "connectionType", default, skip_serializing_if = "Option::is_none")]
    pub connection_type: Option<ConnectionType>,

    /// Controls whether the close (X) button is displayed in the connection
    /// portal. Defaults to `true`.
    #[serde(rename = "showCloseButton", default, skip_serializing_if = "Option::is_none")]
    pub show_close_button: Option<bool>,

    /// Enable dark mode for the connection portal. Defaults to `false`.
    #[serde(rename = "darkMode", default, skip_serializing_if = "Option::is_none")]
    pub dark_mode: Option<bool>,

    /// Language the connection portal renders in. `en` and `pt-BR` ship
    /// today; matching is case- and separator-insensitive. Defaults to `en`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,

    /// Connection portal version to render. Only `v4` is supported and is the
    /// default.
    #[serde(rename = "connectionPortalVersion", default, skip_serializing_if = "Option::is_none")]
    pub connection_portal_version: Option<String>,
}

impl LoginUserRequest {
    /// Creates an empty request (default connection type `read`).
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the brokerage slug to connect directly.
    pub fn broker(mut self, broker: impl Into<String>) -> Self {
        self.broker = Some(broker.into());
        self
    }

    /// Sets the connection type (default: `read`).
    pub fn connection_type(mut self, connection_type: ConnectionType) -> Self {
        self.connection_type = Some(connection_type);
        self
    }

    /// Sets the custom redirect URL.
    pub fn custom_redirect(mut self, url: impl Into<String>) -> Self {
        self.custom_redirect = Some(url.into());
        self
    }
}

/// The response of `Authentication_loginSnapTradeUser`.
///
/// Depending on how the user registered, the API returns either a plain
/// [`LoginRedirectURI`] (the normal case) or an
/// [`EncryptedResponse`] that must be decrypted
/// client-side (users registered with an SSH public key).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum LoginResponse {
    /// A plain Connection Portal URL.
    Redirect(LoginRedirectURI),
    /// An encrypted payload requiring client-side decryption.
    Encrypted(EncryptedResponse),
}

impl LoginResponse {
    /// The Connection Portal URL, if the response was not encrypted.
    pub fn redirect_uri(&self) -> Option<&str> {
        match self {
            LoginResponse::Redirect(r) => Some(r.redirect_uri.as_str()),
            LoginResponse::Encrypted(_) => None,
        }
    }

    /// Whether the response is an encrypted payload.
    pub fn is_encrypted(&self) -> bool {
        matches!(self, LoginResponse::Encrypted(_))
    }
}

/// The Connection Portal redirect URI returned on a plain login response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoginRedirectURI {
    /// Connection Portal link to redirect the user to in order to connect a
    /// brokerage account. Expires in 5 minutes.
    #[serde(rename = "redirectURI")]
    pub redirect_uri: String,
    /// ID identifying the connection portal session.
    #[serde(rename = "sessionId", default)]
    pub session_id: Option<String>,
}

/// An encrypted login response, returned for users registered with an SSH
/// public key.
///
/// Decryption requires two steps (see the API docs for reference code):
/// 1. Decrypt [`encrypted_shared_key`](Self::encrypted_shared_key) with the
///    user's RSA private key (PKCS1 with OAEP).
/// 2. Decrypt [`encrypted_message_data`](Self::encrypted_message_data) with
///    AES-OCB using the shared key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EncryptedResponse {
    /// The shared key, encrypted with the user's SSH public key.
    #[serde(rename = "encryptedSharedKey")]
    pub encrypted_shared_key: String,
    /// The encrypted payload.
    #[serde(rename = "encryptedMessageData")]
    pub encrypted_message_data: EncryptedMessageData,
}

/// The AES-OCB encrypted components of an [`EncryptedResponse`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EncryptedMessageData {
    /// The base64-encoded ciphertext.
    #[serde(rename = "encryptedMessage")]
    pub encrypted_message: String,
    /// The base64-encoded authentication tag.
    #[serde(default)]
    pub tag: Option<String>,
    /// The base64-encoded nonce.
    #[serde(default)]
    pub nonce: Option<String>,
}