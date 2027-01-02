---
title: "Where things are in runifi"
created: 2026-05-13
updated: 2027-01-02
status: active
---

# Where things are in runifi

| Path | What is in it |
| --- | --- |
| `src/main.rs` | Starts the command line and the server, and decides where it listens and who gets in |
| `src/config.rs` | Settings and environment variables |
| `src/cli.rs` | The commands and their options |
| `src/setup.rs` | `runifi setup` |
| `src/mcp/` | The MCP tools, their schemas, and the server's addresses |
| `crates/unifi/` | The part that talks to the controller, and the list of everything it can do |
| `data/` | The lists of official and internal UniFi addresses |
| `xtask/` | Helper commands for maintainers, such as the endpoint check |
| `packages/unifi-rmcp/` | The npm package, which downloads the right program |
| `plugins/unifi/` | The plugin: its description, MCP settings and skill |

## Groups of tools

- **Everyday tools:** `health`, `clients`, `devices`, `wlans`, `alarms`, `events`,
  `sysinfo` and `me`.
- **`official_*`:** UniFi's documented web API (Network Integration API).
- **`unifi_*`:** what UniFi's own web page uses.
- **Combined tools and Wi-Fi history:** use one or more of the above for you.

The older `unifi` tool takes an action and its parameters. It is there for apps that
already use it. For anything new, use the separate tools and their own schemas.
[API coverage](unifi_api_coverage.md) has the exact counts and what is missing.
