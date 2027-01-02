---
title: "Runifi command line"
created: 2026-05-13
updated: 2027-01-02
status: active
---

# Runifi command line

The commands do the same as the tools your AI app gets. Add `--json` to get the raw
answer.

| Command | What you get |
| --- | --- |
| `runifi --help` / `runifi --version` | Help, or the version |
| `runifi clients` / `runifi devices` | What is connected, or your access points, switches and gateways |
| `runifi wlans` / `runifi health` | Your Wi-Fi networks, or how the network is doing |
| `runifi alarms` / `runifi events --limit 20` | Alarms, or what happened lately |
| `runifi sysinfo` / `runifi me` | Details of the controller, or the account behind your API key |
| `runifi doctor --json` | A check of your settings and the connection |
| `runifi setup check --json` | A check of what is installed on this computer |
| `runifi setup repair` / `runifi setup install` | Create the settings folder and file, or copy runifi into `~/.local/bin` |
| `runifi mcp` | The server for an app that starts runifi itself (stdio) |
| `runifi serve` | The server for apps that connect to an address (HTTP) |

## Every other tool

Each tool is also a command, under exactly the same name. These options give it what it
needs: `--param key=value`, `--body-json JSON` and `--limit N`. The JSON must be an
object. This one only reads:

```sh
runifi unifi_list_networks --json
```

To find names and what they need, look at [API coverage](unifi_api_coverage.md) or at the
list of tools in your app. runifi checks what you pass before it calls UniFi.

The command line runs as you and doesn't check permissions like `unifi:admin`. It doesn't
ask whether you are sure either. Before you change something, check the site, the device
and the change.
