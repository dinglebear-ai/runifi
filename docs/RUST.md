---
title: "Build runifi with Rust"
created: 2026-05-15
updated: 2027-01-02
status: active
---

# Build runifi with Rust

This repo uses Rust **1.99.1**, set in `rust-toolchain.toml`. The Cargo workspace asks for
the same version as a minimum. RMCP, the MCP library, is fixed at **3.17.1**. Don't
replace these with "the latest stable".

```sh
rustup show active-toolchain
cargo build --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo run -p xtask -- verify-api-endpoints --mode contract
```

Your system may need some build tools first. Keep what you build on your own computer.

The repo's setup action looks after the CI cache. Don't add shared passwords for it by
hand, and don't claim that it was used without having measured it.

The [README](../README.md) and the release workflows say what is built for each system.
The endpoint check above needs no UniFi controller.
