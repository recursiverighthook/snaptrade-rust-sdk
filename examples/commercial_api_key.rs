//! Commercial API key example: registers a SnapTrade user and uses
//! `userId` / `userSecret` for user-scoped operations.
//!
//! Run with:
//!
//! ```sh
//! SNAPTRADE_CLIENT_ID=... SNAPTRADE_CONSUMER_KEY=... cargo run --example commercial_api_key
//! ```

use snaptrade::{SnaptradeClient, auth::UserScope, models::LoginUserRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client_id = std::env::var("SNAPTRADE_CLIENT_ID")?;
    let consumer_key = std::env::var("SNAPTRADE_CONSUMER_KEY")?;

    // 1) Initialize a client with your clientID and consumerKey.
    let client = SnaptradeClient::builder()
        .commercial_api_key(client_id, consumer_key)
        .build()?;

    // 2) Check that the client is able to make a request to the API server.
    let status = client.api_status.check().await?;
    println!("api status: online={:?}", status.online);

    // 3) Create a new user on SnapTrade.
    //
    // In a real application, use your own stable user identifier here rather
    // than a random UUID, so the same end user always maps to the same SnapTrade
    // user.
    let user_id = format!("example-user-{}", uuid_lite());
    let registration = client.authentication.register_user(&user_id).await?;
    println!("registered user: {}", registration.user_id);

    // Note: a user secret is only generated once. Store it securely; it is
    // required for user-scoped operations under Commercial API key auth.
    let user = UserScope::new(&registration.user_id, &registration.user_secret);

    // 4) Get a Connection Portal URL. Users need this to connect their
    // brokerage to SnapTrade.
    let login = client
        .authentication
        .login_user(&user_id, &LoginUserRequest::new())
        .await?;
    if let Some(redirect_uri) = login.redirect_uri() {
        println!("open this link to connect a brokerage:\n{redirect_uri}");
    }

    println!("After connecting, press Enter to continue...");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;

    // 5) List the user's connections.
    let connections = client.connections.list(&user).await?;
    println!("connections: {}", connections.len());
    for connection in &connections {
        println!(
            "  {} ({})",
            connection.name.as_deref().unwrap_or("<unnamed>"),
            connection.id.as_deref().unwrap_or("<no id>")
        );
    }

    // 6) List accounts for the first connection, if any.
    if let Some(first) = connections.first().and_then(|c| c.id.as_deref()) {
        let accounts = client.connections.list_accounts(first, &user).await?;
        println!("accounts: {}", accounts.results.len());
        for account in &accounts.results {
            println!(
                "  {} {} ({})",
                account.kind_str(),
                account.account_id(),
                account.kind_str()
            );
        }
    } else {
        println!("No brokerage connections found for the user.");
    }

    Ok(())
}

/// A tiny UUID-v4 substitute so the example has no extra dependencies.
fn uuid_lite() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:016x}")
}
