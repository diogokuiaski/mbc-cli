# Copilot instructions

## Project overview

This repository is a Rust 2021 command-line client for the Mercado Bitcoin API.
The CLI is defined in `src/main.rs` with `clap`; API calls and response models
are in `src/api`, environment-backed settings are in `src/config.rs`, errors are
in `src/error.rs`, and RSI-based analysis is in `src/strategy`.

## Development

- Use the Rust toolchain and keep changes compatible with the edition in
  `Cargo.toml`.
- Format changes with `cargo fmt`.
- Run `cargo check` and `cargo test` for Rust changes. Run `cargo clippy
  --all-targets --all-features -- -D warnings` when practical.
- Add focused tests for new behavior and bug fixes; avoid live Mercado Bitcoin
  API calls in tests.
- Keep dependencies minimal. Explain why a dependency is needed before adding
  one.

## Project conventions

- Follow the existing module layout and return the crate's `Result`/`MbcError`
  for API and configuration failures.
- Read configuration through `Config::from_env`; the supported settings are
  `MBC_BASE_URL`, `MBC_TIMEOUT`, and optional `MBC_API_KEY`. Preserve the
  existing defaults unless a change explicitly requires otherwise.
- Keep network operations asynchronous and use the existing `reqwest` client.
- Never log API keys or other credentials. Do not commit `.env` files or
  credentials.
- Keep trading output clearly informational; do not present it as financial
  advice.
