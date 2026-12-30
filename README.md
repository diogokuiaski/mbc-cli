# `mbc-cli`

**A small Rust command-line client for Mercado Bitcoin market data.**

Fetch ticker information, inspect an order book, review recent trades, or run
a simple RSI-based analysis for a Mercado Bitcoin market pair from your terminal.

> **Note:** This project provides market data and educational analysis only. It
> does not place orders and is not financial advice.

## Features

- Fetch ticker, order book, and recent trade data for a coin.
- Print API responses as readable JSON.
- Sample ticker prices and summarize basic RSI signals.
- Configure the API endpoint and request timeout with environment variables.

## Quick start

You will need a recent stable [Rust toolchain](https://www.rust-lang.org/tools/install)
with Cargo.

```sh
git clone https://github.com/diogokuiaski/mbc-cli.git
cd mbc-cli
cargo build --release
```

Run the CLI with Cargo:

```sh
cargo run --release -- --help
cargo run --release -- ticker BTC-BRL
```

Or run the compiled binary directly:

```sh
./target/release/mbc-cli ticker BTC-BRL
```

## Commands

| Command | Description |
| --- | --- |
| `ticker <SYMBOL>` | Fetch the latest ticker for a market pair, such as `BTC-BRL` or `ETH-BRL`. |
| `order-book <SYMBOL>` | Fetch the current order book. |
| `trades <SYMBOL>` | Fetch recent trades. |
| `analyze <SYMBOL> [--ticks <COUNT>]` | Sample ticker prices and summarize RSI signals. |

Examples:

```sh
cargo run --release -- ticker ETH-BRL
cargo run --release -- order-book BTC-BRL
cargo run --release -- trades BTC-BRL
cargo run --release -- analyze BTC-BRL --ticks 10
```

`analyze` defaults to 5 samples and waits one second between samples. It
uses the project's default RSI settings and prints a summary of buy, sell, and
hold signals. It does not execute trades.

## Configuration

The CLI reads these environment variables:

| Variable | Default | Description |
| --- | --- | --- |
| `MBC_BASE_URL` | `https://api.mercadobitcoin.net/api/v4` | Base URL for API requests. |
| `MBC_TIMEOUT` | `30` | Request timeout in seconds. |
| `MBC_API_KEY` | Unset | API key ID (`client_id`) for OAuth2 authentication. |
| `MBC_API_SECRET` | Unset | API key secret (`client_secret`) for OAuth2 authentication. |

The market-data endpoints are public and work without credentials. To
authenticate requests, set both `MBC_API_KEY` and `MBC_API_SECRET`. The CLI
exchanges them at `/oauth2/token` using the `client_credentials` grant and
`global` scope, then sends the returned access token as a Bearer token. Tokens
are cached until shortly before they expire. Generate an API key ID and secret
in your [Mercado Bitcoin account](https://central.ajuda.mercadobitcoin.com.br/servicedesk/customer/portal/22/article/667811896);
never commit your `.env` file.

For example, set a longer timeout for one command:

```sh
MBC_TIMEOUT=60 cargo run --release -- ticker BTC-BRL
```

The application also loads a local `.env` file if present. Do not commit
personal environment files or credentials.

## Development

```sh
cargo fmt
cargo check
cargo test
```

The main modules are `src/api` (HTTP client, endpoints, and response models),
`src/config.rs` (environment-backed settings), and `src/strategy` (RSI signal
analysis).

## License

This project is licensed under the [MIT License](LICENSE).
