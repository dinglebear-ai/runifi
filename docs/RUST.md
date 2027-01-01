---
title: "Rust build and CI setup"
created: 2026-05-15
updated: 2027-01-01
status: active
---

# Rust build and CI setup

The workspace pins Rust **1.99.1** in `rust-toolchain.toml` and declares the same minimum version in its Cargo workspace. The RMCP dependency is pinned to **3.17.1**. These are repository requirements, not the floating stable channel.

```sh
rustup show active-toolchain
cargo build --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo run -p xtask -- verify-api-endpoints --mode contract
```

Install any required native build prerequisites for the target platform. Keep build artifacts local. CI caching is governed by the repository's setup action; do not configure shared credentials manually or claim cache reuse without measured evidence.

Check the root README and the release workflows for platform-specific packaging. Contract tests do not require a live UniFi controller.
