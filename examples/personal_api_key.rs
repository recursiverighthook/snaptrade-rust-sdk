//! Personal API key example: the API key *is* the user context, so no
//! `userId` / `userSecret` is sent on any operation.
//!
//! Run with:
//!
//! ```sh
//! SNAPTRADE_CLIENT_ID=... SNAPTRADE_CONSUMER_KEY=... cargo run --example personal_api_key
//! ```

use snaptrade::{SnaptradeClient, auth::UserScope, models::LoginUserRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client_id = std::env::var("SNAPTRADE_CLIENT_ID")?;
    let consumer_key = std::env::var("SNAPTRADE_CONSUMER_KEY")?;

    // 1) Initialize a client with your personal clientID and consumerKey.
    let client = SnaptradeClient::builder()
        .personal_api_key(client_id, consumer_key)
        .build()?;
    println!("auth mode: {}", client.auth_mode());

    // 2) Check API status.
    let status = client.api_status.check().await?;
    println!("api status: online={:?}", status.online);

    // 3) Personal API keys have a single implicit user. You still pass a
    //    UserScope to user-scoped methods (the SDK ignores its contents under
    //    personal auth), but you never register or store user secrets.
    let user = UserScope::id_only("personal");

    // 4) Get a Connection Portal URL to connect a brokerage.
    let login = client
        .authentication
        .login_user("personal", &LoginUserRequest::new())
        .await?;
    if let Some(redirect_uri) = login.redirect_uri() {
        println!("open this link to connect a brokerage:\n{redirect_uri}");
    }

    println!("After connecting, press Enter to continue...");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;

    // 5) List connections and accounts.
    let connections = client.connections.list(&user).await?;
    println!("connections: {}", connections.len());

    if let Some(first) = connections.first().and_then(|c| c.id.as_deref()) {
        let accounts = client.connections.list_accounts(first, &user).await?;
        println!("accounts: {}", accounts.results.len());
    }

    Ok(())
}
