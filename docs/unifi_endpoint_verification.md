---
title: "How UniFi endpoints are checked"
created: 2026-07-05
updated: 2027-01-02
---

# How UniFi endpoints are checked

There are 3 checks. Only the first runs in CI.

`cargo run -p xtask -- verify-api-endpoints --mode contract` needs no network. It checks that every endpoint is in the list, and has a right path, a permission and a rule for how it may be called. Each of them becomes its own MCP tool. The older `unifi(action=..., params=...)` tool only stays for apps that already use it.

The requests for Wi-Fi and device statistics are written out in full: `unifi_get_client_stats` sends `POST /stat/report/{granularity}.user` with `attrs`, normalized `mac`, and Unix-millisecond `start`/`end` values in the request body. `unifi_get_client_wifi_details` reads the whole `/stat/sta` list and picks the device you asked for. `get_client_rf_history` also puts together the history, the events in the system log and the radio of the access point.

`cargo run -p xtask -- verify-api-endpoints --mode safe_live` also tries the endpoints that only read, on your own controller.

`cargo run -p xtask -- verify-api-endpoints --mode mutating_live` makes real changes. Only use it on a site you can afford to break.

The results of checks on a real controller go to `target/unifi_verification/`. They must not be committed.

If the check reaches its limit of requests, it reports `budget_exhausted` and fails. Raise `UNIFI_VERIFY_MAX_REQUESTS` to try more endpoints.
