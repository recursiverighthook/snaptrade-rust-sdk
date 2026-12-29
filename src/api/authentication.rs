//! The authentication group: registering, listing, deleting SnapTrade users,
//! rotating user secrets, and generating Connection Portal URLs.

use serde_json::{Value, json};

use crate::auth::UserScope;
use crate::client::Inner;
use crate::error::Result;
use crate::models::{LoginResponse, SnapTradeRegisterUserRequestBody, UserIDAndSecret};
use crate::query::QueryBuilder;

/// Register and authenticate SnapTrade users.
#[derive(Clone)]
pub struct AuthenticationApi {
    inner: std::sync::Arc<Inner>,
}

impl AuthenticationApi {
    pub(crate) fn new(inner: std::sync::Arc<Inner>) -> Self {
        Self { inner }
    }

    /// `GET /snapTrade/listUsers` — list all registered SnapTrade user IDs
    /// for this Client ID.
    ///
    /// Not paginated; requires only Commercial API key authentication (no
    /// user credentials).
    pub async fn list_users(&self) -> Result<Vec<String>> {
        let value = self
            .inner
            .send(
                reqwest::Method::GET,
                "/snapTrade/listUsers",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /snapTrade/registerUser` — register a SnapTrade user.
    ///
    /// If the user already exists (same `user_id`), the existing user is
    /// returned unchanged. Registration itself does not authenticate the user
    /// or connect any brokerage; follow up with [`login_user`](Self::login_user) to
    /// obtain a Connection Portal URL.
    pub async fn register_user(&self, user_id: &str) -> Result<UserIDAndSecret> {
        let body = SnapTradeRegisterUserRequestBody {
            user_id: user_id.to_string(),
        };
        self.register_user_with_body(&body).await
    }

    /// Registers a user with the full request body (for future fields).
    pub async fn register_user_with_body(
        &self,
        body: &SnapTradeRegisterUserRequestBody,
    ) -> Result<UserIDAndSecret> {
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                "/snapTrade/registerUser",
                QueryBuilder::new(),
                Some(&serde_json::to_value(body).unwrap_or(Value::Null)),
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `DELETE /snapTrade/deleteUser` — queue a SnapTrade user for deletion.
    ///
    /// Asynchronous: a `USER_DELETED` webhook fires once deletion completes.
    /// Requires only the user id — no user secret.
    pub async fn delete_user(&self, user_id: &str) -> Result<crate::models::DeleteUserResponse> {
        let value = self
            .inner
            .send(
                reqwest::Method::DELETE,
                "/snapTrade/deleteUser",
                QueryBuilder::new(),
                None,
                crate::auth::UserRequirement::UserId,
                Some(&UserScope::id_only(user_id)),
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /snapTrade/login` — generate a Connection Portal URL (or
    /// encrypted payload) for a user to connect their brokerage accounts.
    ///
    /// The portal link expires after 5 minutes; generate it fresh each time.
    pub async fn login_user(
        &self,
        user_id: &str,
        body: &crate::models::LoginUserRequest,
    ) -> Result<LoginResponse> {
        // The login body requires a userId field.
        let mut value = serde_json::to_value(body).unwrap_or_default();
        if value.is_object() {
            value
                .as_object_mut()
                .expect("checked is_object above")
                .insert("userId".to_string(), json!(user_id));
        } else {
            value = json!({ "userId": user_id });
        }
        let result = self
            .inner
            .send(
                reqwest::Method::POST,
                "/snapTrade/login",
                QueryBuilder::new(),
                Some(&value),
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(result).map_err(crate::error::Error::Deserialize)
    }

    /// `POST /snapTrade/resetUserSecret` — rotate a user's secret.
    ///
    /// The old secret stops working immediately. If the new secret is lost
    /// there is no recovery path other than deleting and re-creating the user
    /// and having them reconnect.
    pub async fn reset_user_secret(&self, user_id: &str) -> Result<UserIDAndSecret> {
        // The spec's request body for this endpoint is the UserIDandSecret
        // shape; the userId field is what identifies the user whose secret is
        // rotated.
        let body = json!({ "userId": user_id });
        let value = self
            .inner
            .send(
                reqwest::Method::POST,
                "/snapTrade/resetUserSecret",
                QueryBuilder::new(),
                Some(&body),
                crate::auth::UserRequirement::None,
                None,
            )
            .await?;
        serde_json::from_value(value).map_err(crate::error::Error::Deserialize)
    }
}
