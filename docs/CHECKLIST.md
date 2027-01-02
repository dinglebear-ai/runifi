---
title: "Runifi release checklist"
created: 2026-05-13
updated: 2027-01-02
status: active
---

# Runifi release checklist

- [ ] The version is the same in the Cargo files, the lockfile, the npm package, the server and plugin manifests and the release files.
- [ ] Rust is fixed at 1.99.1 and RMCP at 3.17.1.
- [ ] Formatting, Clippy, all tests and the plugin check pass.
- [ ] The internal reference check and the API endpoint check in `xtask` pass.
- [ ] The tests for tool schemas, the older `unifi` tool and refused calls pass.
- [ ] The command line help, the setup checks, the npm launcher and the container and package checks work.
- [ ] You can tell what was only checked offline from what was read from a real controller. Never change a real network to test a release.
- [ ] You looked at the release files, checksums, CI results and release notes before publishing.
- [ ] If someone asked for the new version to be installed, you checked separately that it runs.

[Rust](RUST.md) has the build commands. [Endpoint checks](unifi_endpoint_verification.md)
says what those checks prove.
