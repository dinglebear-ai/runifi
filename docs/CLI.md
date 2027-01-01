---
title: "Runifi command-line reference"
created: 2026-05-13
updated: 2027-01-01
status: active
---

# Runifi command-line reference

The direct CLI shares the UniFi service and capability registry with MCP. Pass `--json` for machine-readable command output.

| Command | Result |
| --- | --- |
| `runifi --help` / `runifi --version` | Command help or version |
| `runifi clients` / `runifi devices` | Connected clients or network devices |
| `runifi wlans` / `runifi health` | WLANs or site health |
| `runifi alarms` / `runifi events --limit 20` | Alerts or recent events |
| `runifi sysinfo` / `runifi me` | Controller information or current user |
| `runifi doctor --json` | Preflight diagnostic |
| `runifi setup check --json` | Local setup check |
| `runifi setup repair` / `runifi setup install` | Explicit repair or local binary install |
| `runifi mcp` | MCP stdio transport |
| `runifi serve` | MCP streamable HTTP |

Generated actions take their exact registered names and optional `--param key=value`, `--body-json JSON`, and `--limit N`. The body argument must be a JSON object. Example read operation:

```sh
runifi unifi_list_networks --json
```

Use [API coverage](unifi_api_coverage.md) and MCP tool discovery to check available names and required parameters. Generated parameters are validated by the capability dispatcher. The direct CLI is a trusted local interface; it does not enforce the HTTP MCP client scopes. Perform mutations only after confirming the intended site, device and change.
