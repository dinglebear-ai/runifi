---
title: "Runifi component inventory"
created: 2026-05-13
updated: 2027-01-01
status: active
---

# Runifi component inventory

| Source | Responsibility |
| --- | --- |
| `src/main.rs` | CLI and MCP startup, HTTP binding/auth selection |
| `src/config.rs` | Local settings and environment overrides |
| `src/cli.rs` | Direct commands and generated-action arguments |
| `src/setup.rs` | Local setup and repair commands |
| `src/mcp/` | RMCP tool projection, schemas, dispatch, routes |
| `crates/unifi/` | Controller client, capability registry, API models and service |
| `data/` | Official and internal Network endpoint source inventories |
| `xtask/` | Maintainer tooling and endpoint contract verification |
| `packages/unifi-rmcp/` | npm launcher |
| `plugins/unifi/` | Plugin metadata, MCP configuration and agent skill |

## Tool families

The MCP server lists and calls atomic registered tools, including the preserved conveniences `health`, `clients`, `devices`, `wlans`, `alarms`, `events`, `sysinfo` and `me`. The `official_*` tools come from the documented Network Integration API; `unifi_*` tools model internal Network controller operations. Hybrid aliases and the RF history tool augment these operations.

The old `unifi` tool accepts an explicit action and parameters for legacy consumers; new consumers should use the named operation and its discovered schema. See [API coverage](unifi_api_coverage.md) for authoritative current counts and gaps.
