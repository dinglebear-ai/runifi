---
name: unifi
description: >
  Use this skill whenever the user asks about their UniFi network — connected clients, who's
  on the WiFi, which devices are online, access points, switches, gateways, network health,
  site health, active alarms, network events, WiFi configurations (SSIDs), client RF/RSSI history,
  retries/roams, controller sysinfo, or their authenticated UniFi identity. This skill covers the unifi-rmcp MCP server, a Rust bridge
  to official and internal UniFi APIs via X-API-KEY. Legacy convenience actions are read-only;
  mutating actions require explicit admin authorization. Trigger phrases include: "UniFi clients",
  "connected clients", "who's on the network", "UniFi devices", "access points", "APs",
  "UniFi switches", "WiFi networks", "WLAN config", "SSIDs", "network health", "UniFi health",
  "site health", "UniFi alarms", "network alerts", "network events", "UniFi events",
  "sysinfo", "controller version", "UniFi me". Always use this skill rather than guessing
  at curl commands or API paths — the UniFi REST API has several gotchas around path prefixes
  and auth that this skill encodes.
---

# UniFi Skill (unifi-rmcp)

Access to a UniFi network controller via the **unifi-rmcp** MCP server. Data is fetched from the documented Network Integration API or internal controller APIs using X-API-KEY authentication. Mutating actions require MCP admin authorization.

## Quick Reference

Use the **atomic MCP tools directly**. Tool names match registered capabilities, so Code Mode and MCP clients can discover the exact operation and schema without routing through an `action` string.

```text
clients()                                      # who's connected
devices()                                      # APs, switches, gateways
health()                                       # site health summary
events(limit=25)                               # recent controller events
unifi_get_client_wifi_details(client_mac=...) # current client RF snapshot
unifi_get_client_stats(client_id=..., duration="daily")
get_client_rf_history(client_mac=..., duration="daily")
official_list_clients(siteId="<uuid>")
```

The deprecated, unlisted compatibility router still accepts `unifi(action="...", params={...})` for older consumers. Do not choose it for new calls when the atomic tool exists.

Atomic surface summary:

- `official_*`: 84 documented Network Integration API operations; mutating operations require admin authorization.
- `unifi_*`: 271 model-backed internal controller endpoint operations.
- Legacy conveniences: 8 direct tools including `clients`, `devices`, `wlans`, `health`, `alarms`, `events`, `sysinfo`, and `me`.
- Hybrid actions: 5 direct read tools that use internal APIs by default and official APIs when `siteId` or `prefer="official"` is supplied.
- RF composite: `get_client_rf_history` correlates current RF state, historical client samples, paginated system-log association/roam/disconnect events, and current AP radio context; a warning is returned if the 10,000-event safety cap is reached.
- Total atomic tools: 369, excluding the unlisted `unifi` compatibility router.

---

## Tier 1 — Atomic MCP Tools (preferred)

Discover and call the capability-named tool directly. The server advertises per-tool auth scope and an input schema for every atomic operation. Use the discovered schema for each tool: official operations expose documented typed path, query and body parameters; internal operations expose known fields and controller-specific JSON where the firmware varies. RF and hybrid operations have dedicated typed schemas.

### Tool Reference

| tool/family | description | notable inputs |
|-------------|-------------|----------------|
| `clients` | Connected wireless and wired clients | none |
| `devices` | Network devices: APs, switches, gateways | none |
| `wlans` | WiFi network configurations | none |
| `health` | Site health summary | none |
| `events` | Recent controller events | optional `limit` |
| `unifi_get_client_wifi_details` | Current connected-client RF snapshot from `/stat/sta` | `client_mac` |
| `unifi_get_client_stats` | Historical client report | `client_id`; optional `granularity`, `duration`, `start`, `end`, `attrs` |
| `get_client_rf_history` | Correlated RF/client timeline | one of `client_id`, `client_mac`, `ip`; optional range controls and `ap_mac` |
| `official_*` | Documented Network Integration API under `/proxy/network/integration/v1` | direct path params such as `siteId`, `networkId`; optional `query`/`body` |
| `unifi_*` | Internal controller-compatible endpoint operations | path params when present; optional `query`/`body` |
| hybrid tools | `list_clients`, `list_devices`, `list_networks`, `list_wifi`, `get_system_info` | internal by default; `siteId` or `prefer="official"` selects official API |

Historical client reports use `POST /stat/report/{granularity}.user` with the requested RF/statistics attributes, client MAC, and millisecond `start`/`end` range in the request body. Supported granularities are `5minutes`, `hourly`, `daily`, and `monthly`.

`/stat/session` is hotspot/captive-portal authorization history, not normal WiFi association history. For connect/disconnect/roam correlation, use `get_client_rf_history`, which reads the system log.

### Discover the right tool

The 369 tool names cover the controller and site inventory, clients and
devices, Wi-Fi configuration, RF history and current quality, events and
health, statistics/reporting, Network Integration objects, configuration and
administrative API operations. Official schemas describe the supported
query fields and body structures; controller-dependent internal schemas may
offer optional JSON bodies with known field hints. Check the live tool
description, required arguments and authorization before planning any change.
Do not infer that an offline request-contract entry is verified on the
connected controller or every firmware version.

For read-only exploration use `list_clients()`, `list_devices()`,
`list_networks()`, `list_wifi()`, and `get_system_info()`. Use
`prefer="official"` and an explicit `siteId` only when choosing the
documented Integration API for that site. The configured site is the default
on the standard official operations; query filters and pagination depend on
the endpoint's advertised schema.

For RF history, select a single client identity (MAC, client ID or current
IP), a duration preset (`hourly`, `daily`, `weekly`, `monthly`) or explicit
Unix-millisecond `start` and `end`. Optional `ap_mac` selects the AP context.
Older statistics callers may provide `body` or `query` containing
`mac`, `attrs`, `start`, and `end`; do not duplicate fields or supply two
client selectors. Use the separate atomic tool for the current Wi-Fi snapshot.
An unavailable current AP or system-log correlation is not proof of a
successful connection or a network outage.

### Response Shape

Internal controller actions usually return: `{"meta": {"rc": "ok"}, "data": [...]}`

Always index into `["data"]` for the actual records.

Official `official_*` actions return the documented Network Integration API response shape for that endpoint. Hybrid actions return the shape of whichever family they resolve to.

**Exception — `me`:** Returns `{"data": {...}}` (object, not array). The `/api/self` endpoint
it calls does not use the `/proxy/network` prefix — this is intentional and unique to this action.

### Example Calls

```text
clients()
# → data[].{hostname, mac, ip, is_wired, essid, sw_port}

devices()
# → data[].{name, model, type, mac, ip, state, state_str}

health()
# → data[].{subsystem, status, num_ap, num_disconnected, num_user, num_guest}

events(limit=25)
# → data[] event records

unifi_get_client_wifi_details(client_mac="aa:bb:cc:dd:ee:ff")
# → normalized current signal/noise/SNR/rates/retries/channel/band/AP fields

unifi_get_client_stats(client_id="aa:bb:cc:dd:ee:ff", duration="daily", granularity="hourly")
# → historical /stat/report/hourly.user response

get_client_rf_history(client_mac="aa:bb:cc:dd:ee:ff", duration="daily")
# → {client, range, current, ap_context, timeline, warnings, session_semantics}

official_list_clients(siteId="<uuid>")
# → documented Network Integration API response
```

For an older caller that only knows the router, `unifi(action="clients")` remains available as deprecated compatibility behavior.

---

## Tier 2 — CLI Binary (fallback when MCP is unavailable)

Use the installed `runifi` binary on PATH. The plugin uses this same executable
for Claude Code and Codex. If missing, follow the installation instructions in
the repository README; on macOS use a native build. Use `runifi setup check --json`
to validate config. Do not start an unconfigured HTTP server or expose credentials.

| command | output |
|---------|--------|
| `runifi clients` | HOSTNAME / MAC / IP / TYPE / SSID or PORT |
| `runifi devices` | NAME / TYPE / MAC / STATE / IP |
| `runifi wlans` | SSID / BAND / VLAN / SECURITY |
| `runifi health` | subsystem status with AP and client counts |
| `runifi alarms` | `[key] message` per alarm |
| `runifi events [--limit N]` | recent controller events; optional limit truncates returned events |
| `runifi sysinfo` | Version, Build, Hostname, Uptime, Timezone |
| `runifi me` | Name, Email, Role, Super admin flag |

All commands accept `--json` for raw JSON output.

```bash
# Examples
runifi clients
runifi devices --json
runifi health
```

---

## Tier 3 — Direct REST API (emergency fallback)

Use when neither MCP nor CLI is available. Requires `UNIFI_URL` and `UNIFI_API_KEY` in environment.

**Auth:** `X-API-KEY` header — only works on UniFi OS consoles (UDM, UDR, UCG, UX, UDW).
**TLS:** Prefer the controller’s trusted certificate; if using a self-signed certificate, configure trust explicitly.
**Site:** Defaults to `default`.

**UDM/UniFi OS paths** (include `/proxy/network` prefix):

```bash
SITE=${UNIFI_SITE:-default}

# Clients
curl -sS "$UNIFI_URL/proxy/network/api/s/$SITE/stat/sta" \
  -H "X-API-KEY: $UNIFI_API_KEY" | jq '.data[] | {hostname, mac, ip, is_wired}'

# Devices
curl -sS "$UNIFI_URL/proxy/network/api/s/$SITE/stat/device" \
  -H "X-API-KEY: $UNIFI_API_KEY" | jq '.data[] | {name, type, mac, ip, state}'

# WLANs
curl -sS "$UNIFI_URL/proxy/network/api/s/$SITE/rest/wlanconf" \
  -H "X-API-KEY: $UNIFI_API_KEY" | jq '.data[] | {name, band, security, enabled}'

# Health
curl -sS "$UNIFI_URL/proxy/network/api/s/$SITE/stat/health" \
  -H "X-API-KEY: $UNIFI_API_KEY" | jq '.data'

# Alarms
curl -sS "$UNIFI_URL/proxy/network/api/s/$SITE/rest/alarm" \
  -H "X-API-KEY: $UNIFI_API_KEY" | jq '.data[] | {key, msg}'

# Events
curl -sS "$UNIFI_URL/proxy/network/api/s/$SITE/rest/event" \
  -H "X-API-KEY: $UNIFI_API_KEY" | jq '.data[]'

# Sysinfo
curl -sS "$UNIFI_URL/proxy/network/api/s/$SITE/stat/sysinfo" \
  -H "X-API-KEY: $UNIFI_API_KEY" | jq '.data[0]'

# Me
curl -sS "$UNIFI_URL/proxy/network/api/self" \
  -H "X-API-KEY: $UNIFI_API_KEY" | jq '.data'
```

**Legacy controllers** (`UNIFI_LEGACY=true`, typically port 8443): use the same paths but
omit the `/proxy/network` prefix entirely.

---

## Key Gotchas

1. **`me` has a unique path.** On modern UniFi OS hardware it uses
   `/proxy/network/api/self` rather than the site-scoped `/api/s/{site}` prefix.

2. **`wlans` is configuration, not client counts.** It returns SSID names, band, security
   mode, and VLAN settings. To count clients per SSID, cross-reference `clients` by `essid`.

3. **Wireless vs wired clients.** In `clients` data: `is_wired=false` means wireless — check
   `essid` for the SSID. `is_wired=true` means wired — check `sw_port` for the switch port.

4. **Device state.** In `devices` data: `state==1` means connected. Prefer `state_str` for
   human display; fall back to checking `state==1` when `state_str` is absent.

5. **Self-signed TLS is expected.** The UniFi controller uses a self-signed certificate by
   default. `UNIFI_SKIP_TLS_VERIFY=true` is the default in unifi-rmcp; prefer explicit certificate trust.

6. **`meta.rc` should be `"ok"`.** If the UniFi API returns an error, `meta.rc` will not be
   `"ok"`. The client raises an HTTP error in this case, so you'll see an anyhow error rather
   than an unexpected data shape.

---

## Environment Variables

| Variable | Purpose | Default |
|----------|---------|---------|
| `UNIFI_URL` | Controller base URL, e.g. `https://192.168.1.1` | required |
| `UNIFI_API_KEY` | X-API-KEY header value | required |
| `UNIFI_SITE` | Site name | `default` |
| `UNIFI_SKIP_TLS_VERIFY` | Skip TLS certificate check | `true` |
| `UNIFI_LEGACY` | Omit `/proxy/network` prefix (legacy controllers) | `false` |
| `UNIFI_MCP_HOST` | HTTP MCP bind host (not the controller URL) | loopback |
| `UNIFI_MCP_PORT` | MCP server bind port | `40030` |
| `UNIFI_MCP_TOKEN` | Static bearer token for MCP auth | — |
| `UNIFI_MCP_NO_AUTH` | Disable MCP auth (loopback only) | — |

HTTP authentication and origin/host settings are server-only configuration.
Use the installed server's documented configuration options, including
`UNIFI_MCP_AUTH_MODE`, `UNIFI_MCP_PUBLIC_URL`,
`UNIFI_MCP_ALLOWED_HOSTS`, `UNIFI_MCP_ALLOWED_ORIGINS`, and
`UNIFI_MCP_AUTH_ADMIN_EMAIL`. Do not put secrets in plugin manifests.
For stdio, use the user's existing locally configured Runifi instance.
