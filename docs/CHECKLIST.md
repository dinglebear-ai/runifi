---
title: "Runifi release readiness checklist"
created: 2026-05-13
updated: 2027-01-01
status: active
---

# Runifi release readiness checklist

- [ ] Match versions across Cargo manifests, lockfile, npm package, server/plugin manifests and release metadata.
- [ ] Confirm the pinned Rust 1.99.1 and RMCP 3.17.1 versions.
- [ ] Run formatting, Clippy, workspace tests, and plugin-layout validation.
- [ ] Run internal reference validation and API endpoint contracts through `xtask`.
- [ ] Confirm named MCP schemas, legacy compatibility, and authorization-denial tests.
- [ ] Validate CLI help, setup checks, npm launcher and container/package contracts.
- [ ] Distinguish contract-only coverage from live read evidence; do not exercise production mutations as a release test.
- [ ] Review release artifacts, checksums, CI results and release notes before publishing.
- [ ] Confirm deployment and health separately if an operator requested installation.

See [Rust](RUST.md) for build commands and [Endpoint verification](unifi_endpoint_verification.md) for coverage proof.
