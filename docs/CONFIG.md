---
title: "Runifi settings"
created: 2026-05-13
updated: 2027-01-02
status: active
---

# Runifi settings

runifi looks in these places. What comes later wins:

1. The defaults below.
2. `config.toml` in the folder you start runifi from.
3. `~/.unifi-rmcp/.env`, or `/data/.env` in a container.
4. Environment variables.

runifi won't start if the `.env` file is a symlink. `runifi doctor` and `runifi setup`
don't read the `.env` file.

## Your controller

| Environment variable | In `config.toml` under `[unifi]` | Default |
| --- | --- | --- |
| `UNIFI_URL` | `url` | empty: set the address of your controller |
| `UNIFI_API_KEY` | `api_key` | empty: set your API key, and keep it secret |
| `UNIFI_SITE` | `site` | `default` |
| `UNIFI_SKIP_TLS_VERIFY` | `skip_tls_verify` | `true`. Safer is `false` with a trusted certificate |
| `UNIFI_LEGACY` | `legacy` | `false`. `true` is for older controllers without UniFi OS |

## The server

| Environment variable | In `config.toml` under `[mcp]` | Default |
| --- | --- | --- |
| `UNIFI_MCP_HOST` | `host` | `0.0.0.0`, every network. Use `127.0.0.1` for this computer only |
| `UNIFI_MCP_PORT` | `port` | `40030` |
| `UNIFI_MCP_TOKEN` | `api_token` | empty. Whoever has this password can change your network |
| `UNIFI_MCP_ALLOWED_HOSTS` | `allowed_hosts` | empty. Names or addresses other computers use to reach runifi. It refuses others |
| `UNIFI_MCP_ALLOWED_ORIGINS` | `allowed_origins` | empty. More websites that may call runifi |
| `UNIFI_MCP_AUTH_MODE` | `auth.mode` | `bearer`. See [Sign-in with Google](OAUTH.md) |
| `UNIFI_MCP_PUBLIC_URL` | `auth.public_url` | empty |
| `UNIFI_MCP_NO_AUTH` | `no_auth` | `false`. Never turn this on for a server that others can reach |
| none | `server_name` | `unifi-rmcp` |

Separate several hosts or websites with commas. Keep keys and passwords out of files you
commit. [Keep it safe](GUARDRAILS.md) explains who gets in with which settings.

Sign-in with Google only reads environment variables and the `.env` file. Other values
under `[mcp.auth]` in `config.toml` don't change anything: [use these
instead](OAUTH.md#settings).
