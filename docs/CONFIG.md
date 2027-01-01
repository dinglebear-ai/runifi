---
title: "Runifi configuration reference"
created: 2026-05-13
updated: 2027-01-01
status: active
---

# Runifi configuration reference

Settings start with compiled defaults. A `config.toml` file in the working directory overrides those defaults, then environment settings override the corresponding fields. Normal CLI/server startup also loads `~/.unifi-rmcp/.env` (or `/data/.env` in containers) without replacing already-set environment variables; symlinked dotenv files are refused. Doctor runs before that automatic dotenv load.

## Controller

| Environment variable | TOML field in `[unifi]` | Default |
| --- | --- | --- |
| `UNIFI_URL` | `url` | empty; supply the controller URL |
| `UNIFI_API_KEY` | `api_key` | empty; supply securely |
| `UNIFI_SITE` | `site` | `default` |
| `UNIFI_SKIP_TLS_VERIFY` | `skip_tls_verify` | `true`; prefer `false` and a trusted certificate |
| `UNIFI_LEGACY` | `legacy` | `false` |

Legacy mode targets older controllers that lack the UniFi OS network proxy prefix.

## HTTP MCP

| Environment variable | TOML field in `[mcp]` | Default |
| --- | --- | --- |
| `UNIFI_MCP_HOST` | `host` | `0.0.0.0`; prefer explicit loopback for local use |
| `UNIFI_MCP_PORT` | `port` | `40030` |
| `UNIFI_MCP_TOKEN` | `api_token` | unset; privileged bearer token |
| `UNIFI_MCP_ALLOWED_HOSTS` | `allowed_hosts` | additional host allowlist entries |
| `UNIFI_MCP_ALLOWED_ORIGINS` | `allowed_origins` | additional origin allowlist entries |
| `UNIFI_MCP_AUTH_MODE` | `auth.mode` | `bearer`; see [OAuth](OAUTH.md) |
| `UNIFI_MCP_PUBLIC_URL` | `auth.public_url` | unset |
| `UNIFI_MCP_NO_AUTH` | `no_auth` | false; never enable for a shared listener |

List settings are comma-separated environment values. Keep key/token material out of tracked files. See [Guardrails](GUARDRAILS.md) for the trust model, including the unauthenticated local transport and non-loopback restrictions.
