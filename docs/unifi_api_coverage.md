---
title: "UniFi API coverage"
created: 2026-07-05
updated: 2027-01-02
---

# UniFi API coverage

What runifi can reach in UniFi, where that list comes from, and how sure we are of it.

## Where the list comes from

- UniFi's documented API: `data/unifi_official_network_v11_1_69.json`
- The internal endpoints: `data/unifi_internal_endpoint_models.json`

## The 3 kinds

- `official`: UniFi's documented Network Integration API, under `/proxy/network/integration/v1`.
- `internal`: what UniFi's own web page uses, under `/proxy/network/api/s/{site}` and `/proxy/network/v2/api/site/{site}`.
- `hybrid`: tools that use the internal API, and switch to the documented one when you pass `siteId` or `prefer="official"`.

## The counts

| What | How many |
|---|---:|
| Official tools | 84 |
| Internal tools | 271 |
| Everyday tools, tried on a real controller: `clients`, `devices`, `wlans`, `health`, `alarms`, `events`, `sysinfo`, `me` | 8 |
| Hybrid tools | 5 |
| Combined Wi-Fi history: `get_client_rf_history` | 1 |
| **All MCP tools** | **369** |

- The internal list started from 180 rows of a reference. 5 of those are helpers, not
  controller endpoints, so they are counted but aren't tools.
- The older `unifi(action=..., params=...)` tool still works, but isn't in the 369.

## How each one works

| Action | Kind | Endpoint | How |
|---|---|---|---|
| `official_*` | official | `/proxy/network/integration/v1/...` | handled by general code |
| `clients` | internal | `GET /stat/sta` | its own code, as before |
| `devices` | internal | `GET /stat/device` | its own code, as before |
| `wlans` | internal | `GET /rest/wlanconf` | its own code, as before |
| `health` | internal | `GET /stat/health` | its own code, as before |
| `alarms` | internal | `GET /rest/alarm` | its own code, as before |
| `events` | internal | `GET /rest/event` | its own code, as before |
| `sysinfo` | internal | `GET /stat/sysinfo` | its own code, as before |
| `me` | internal | `GET /proxy/network/api/self` | its own code, as before |
| `unifi_list_alarms` | internal | `POST /v2/system-log/critical` | handled by general code |
| `unifi_get_client_wifi_details` | internal | `GET /stat/sta` | its own code. Reads all devices and picks yours |
| `unifi_get_client_stats` | internal | `POST /stat/report/{granularity}.user` | its own code. The body holds `attrs`, the MAC address, `start` and `end` |
| `get_client_rf_history` | combined | client report + `/stat/sta` + `/v2/system-log/all` + `/stat/device` | its own code. Puts everything on one timeline |
| `unifi_get_network_health` | internal | `GET /stat/health` | handled by general code |
| `unifi_list_networks` | internal | `GET /rest/networkconf` | handled by general code |
| `unifi_list_port_forwards` | internal | `GET /rest/portforward` | handled by general code |
| `unifi_trigger_rf_scan` | internal | `POST /cmd/devmgr` | handled by general code. Needs `unifi:admin` |
| `list_clients` | hybrid | official clients or `clients` | picks the right API |
| `list_devices` | hybrid | official devices or `devices` | picks the right API |
| `list_networks` | hybrid | official networks or `unifi_list_networks` | picks the right API |
| `list_wifi` | hybrid | official WiFi or `wlans` | picks the right API |
| `get_system_info` | hybrid | official info or `sysinfo` | picks the right API |

**Official.** Every operation in `data/unifi_official_network_v11_1_69.json` is in runifi's list of capabilities, with a right path and a permission. Each was at least checked offline. Every capability is its own MCP tool, and the tool's name is the name of the action. The older `unifi` tool takes that name as `action`. CI only does the offline check. Trying a real controller is up to you.

**Internal.** The tools come from the rows in `data/unifi_internal_endpoint_models.json` that have `runtime=true`. The 5 helpers are in the list too, but they aren't endpoints and can't be called. A generated tool asks for each part of the path by name, and has a general `query` or `body` where needed. The statistics and Wi-Fi history tools describe every field.

**History of a device.** This uses `POST /stat/report/{granularity}.user`, not GET. The body holds the values you want, the MAC address, and `start` and `end` in Unix milliseconds. `granularity` is `5minutes`, `hourly`, `daily` or `monthly`. When a device connected, left or moved to another access point comes from `/v2/system-log/all`. `/stat/session` isn't used for that, because it only covers guests on a hotspot page. The log is read page by page, up to `total_page_count` or a page that isn't full. It stops at 100 pages or 10,000 events, with a warning.

For internal endpoints, the check proves that the tool exists and its address is built right. Not every one describes each of its fields yet. That work is still to do.

## Check the endpoints

Without a network:

```bash
cargo run -p xtask -- verify-api-endpoints --mode contract
```

On a real controller, reading only:

```bash
UNIFI_URL=https://<gateway> \
UNIFI_API_KEY=<network-api-key> \
UNIFI_SITE=default \
UNIFI_SITE_ID=<official-site-uuid> \
UNIFI_SKIP_TLS_VERIFY=true \
cargo run -p xtask -- verify-api-endpoints --mode safe_live
```

The results go to `target/unifi_verification/`. They must not be committed.

What the results mean:

- `live_ok`: a real controller answered well (2xx).
- `contract_ok`: checked offline. It is in the list, and its path, permission and rules are right.
- `requires_fixture`: it needs the ID of something real before it can be tried. Counted, but not tried.
- `unsupported`: it is in the reference, but isn't a tool.
- `auth_failed`: the API key was refused or has too few rights.
- `server_error`: the call failed, or the controller answered with 5xx.
- `skipped`: this check leaves it out, or the limit of requests was reached.
- `budget_exhausted`: the limit of requests was reached. The check then fails.

A third mode, `mutating_live`, makes real changes. Only use it on a site you can afford to break. It is never the default.

## Network 11.1.69 and other projects

The [official specification](https://developer.ui.com/network/v11.1.69/openapi.json)
has 79 operations. The [developer portal](https://developer.ui.com/network/v11.1.69/getnetworksoverviewpage)
also describes 5 connector methods. The 6 that came after 10.3.58 look up
hotspot guests, end their access and handle personal Wi-Fi passwords. Update the list with
`cargo run -p xtask -- refresh-official-api`, then run `python3 scripts/network_inputs.py`
to make the schemas again. The 5 connector methods only take what their schema allows,
not any URL.

96 actions were added to the first 175. They were compared with the code of these
projects, not with a real controller:

- [Art of WiFi](https://github.com/Art-of-WiFi/UniFi-API-client/tree/ed80728):
  site and station management, guest history, tags, settings and AP reports.
- [aiounifi](https://github.com/Kane610/aiounifi/tree/ca3c27b):
  traffic rules, DPI applications, firewall zones and speed tests.
- [Unpoller](https://github.com/unpoller/unifi/tree/611b7b0):
  WAN health, load balancing, ISP status and UPS devices.
- [UniFi MCP](https://github.com/sirkirby/unifi-mcp/tree/920cf48):
  NAT, dynamic DNS, Matter, Thread, firewall ordering and traffic routes.

Use `unifi_list_active_clients` with `{"query":{"include_traffic_usage":true}}`.
Tools for one device, like `unifi_block_client`, take `mac` directly. Older apps can still
send it in `body`. The tool decides which command is sent, so nobody can pass their own.
To update a whole setting you need its ID and a body the controller accepts. Read the
current record first: don't assume that a partial PUT keeps the other settings.

The internal API differs by model and version. runifi doesn't do everything those projects
do. It leaves out logging in to the controller, handling API keys or cookies, changing
admin accounts, installing controller firmware, calling any URL, and comparing saved
copies on your computer. An offline check never means that a tool works on your
controller.
