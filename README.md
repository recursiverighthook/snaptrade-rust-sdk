# snaptrade (community Rust SDK)

A community-built, hand-written Rust SDK for the [SnapTrade](https://snaptrade.com)
brokerage API. Async-first (tokio + reqwest), with an optional blocking facade.

> **Disclaimer:** this is an unofficial, community-maintained SDK. It is not
> endorsed by or affiliated with SnapTrade. See the official multi-language SDKs
> at <https://github.com/snaptrade/snaptrade-sdks> for the normative API
> documentation.

## Features

- **Async core** built on `tokio` + `reqwest` (rustls TLS, no OpenSSL).
- **Blocking facade** behind the default `blocking` feature
  (`snaptrade::blocking::BlockingClient`).
- **All three auth modes**: Commercial API key (HMAC-signed requests with
  `userId`/`userSecret` user scoping), Personal API key (signed, key is the
  user context), and OAuth Bearer (header only).
- **Request signing built in** — HMAC-SHA256 over a canonicalized
  `{content, path, query}` payload, verified against the official Python SDK's
  algorithm with golden-vector tests. You never sign anything yourself.
- **Deterministic query construction** — the exact bytes signed are the exact
  bytes sent; sensitive query parameters are redacted from error messages.
- **Faithful models** — wire names (the API mixes `camelCase` and
  `snake_case`) are handled by serde so Rust code only sees `snake_case`.

## Quick start

```toml
[dependencies]
snaptrade = { path = "../snaptrade-rust-sdk" } # or the published crate
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

### Commercial API key

```rust
use snaptrade::{SnaptradeClient, auth::UserScope, models::LoginUserRequest};

#[tokio::main]
async fn main() -> Result<(), snaptrade::Error> {
    let client = SnaptradeClient::builder()
        .commercial_api_key("YOUR_CLIENT_ID", "YOUR_CONSUMER_KEY")
        .build()?;

    // Register (or look up) a SnapTrade user for your end user.
    let registration = client.authentication.register_user("my-stable-user-id").await?;
    let user = UserScope::new(&registration.user_id, &registration.user_secret);

    // Generate a Connection Portal URL so the user can connect a brokerage.
    let login = client.authentication
        .login_user(&registration.user_id, &LoginUserRequest::new())
        .await?;
    if let Some(url) = login.redirect_uri() {
        println!("connect here: {url}");
    }

    // List accounts.
    let accounts = client.account_information.list_all_user_accounts(&user).await?;
    for account in accounts.results {
        println!("{} {}", account.kind_str(), account.account_id());
    }
    Ok(())
}
```

### Personal API key

```rust
use snaptrade::{SnaptradeClient, auth::UserScope};

# async fn docs() -> Result<(), snaptrade::Error> {
let client = SnaptradeClient::builder()
    .personal_api_key("YOUR_CLIENT_ID", "YOUR_CONSUMER_KEY")
    .build()?;

// User-scoped methods still take a UserScope; its contents are ignored
// (and never sent on the wire) under personal auth.
let user = UserScope::id_only("personal");
let accounts = client.account_information.list_all_user_accounts(&user).await?;
# Ok(())
# }
```

### Blocking (no async runtime in your app?)

```rust
use snaptrade::blocking::BlockingClient;

fn main() -> Result<(), snaptrade::Error> {
    let client = BlockingClient::new(
        snaptrade::SnaptradeClient::builder()
            .commercial_api_key("YOUR_CLIENT_ID", "YOUR_CONSUMER_KEY")
            .build()?,
    )?;

    let status = client.check_api_status()?;
    Ok(())
}
```

## API groups

All groups are fields on `SnaptradeClient`:

| Group | Field | Covers |
|---|---|---|
| API status | `client.api_status` | `check` |
| Authentication | `client.authentication` | register / list / delete users, login, reset secret |
| Connections | `client.connections` | list / detail / delete / refresh / sync / disable, connection accounts, return rates |
| Account information | `client.account_information` | accounts, balances (v2), positions, orders, balance history, return rates, activities, transactions |
| Trading | `client.trading` | place / cancel / replace orders (manual, force, simple, complex, mleg, crypto), order impact |
| Reference data | `client.reference_data` | brokerages, institutions, instruments, symbols, exchanges, partner info |
| Management | `client.management` | usage stats, Trade Detection subscriptions |

## Errors

All fallible operations return `snaptrade::Result<T>` (`snaptrade::Error`):

- `Error::Api { status, .. }` — non-2xx response. Use `err.status()`,
  `err.message()`, `err.code()`, `err.body()`, `err.is_rate_limited()`,
  `err.is_unauthorized()`.
- `Error::Transport` — connection-level failure; sensitive query parameters
  (`clientId`, `timestamp`, `userId`, `userSecret`) are redacted from the
  message.
- `Error::MissingUserCredentials` / `Error::MissingUserSecret` — a
  user-scoped operation was called without the credentials Commercial API key
  auth requires.
- `Error::Deserialize` — the response body did not match the expected model.
- `Error::Config` — client misconfiguration (e.g. no auth mode selected).

## Signing

For API-key modes the SDK signs every request:

1. Build the signature payload `{"content": <body or null>, "path": <path>,
   "query": <raw query string>}`.
2. Canonicalize: object keys sorted at every level, compact separators.
3. HMAC-SHA256 with the raw `consumerKey` bytes; base64-encode → `Signature`
   header.

The same canonical JSON is used for the wire body, so signed bytes and sent
bytes always agree. Golden-vector tests pin this against the official Python
SDK's implementation.

## Development

```sh
cargo test          # unit + integration (wiremock) tests
cargo clippy --all-targets
cargo doc --open
```

## License

MIT — see [LICENSE](LICENSE). Mirrors the license of the official SnapTrade
SDKs.
