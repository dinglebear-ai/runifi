---
title: "Sign-in with Google"
created: 2026-05-13
updated: 2027-01-02
status: active
---

# Sign-in with Google

With this, people sign in to runifi with their Google account instead of sharing one
password.

## Set it up

1. Give runifi an `https://` address through a reverse proxy, such as
   `https://unifi-mcp.example.com`.
2. Create an OAuth client at Google. Register exactly the return address that runifi
   uses: your address followed by `/auth/google/callback`.
3. Set the settings below as environment variables or in `~/.unifi-rmcp/.env`. runifi
   doesn't read them from `config.toml`.
4. Also set `UNIFI_MCP_TOKEN`. runifi won't start on a network without it, even with
   sign-in turned on. Apps that send this token get in without signing in, and can change
   your network, so keep it to yourself.
5. Connect a test app before you rely on it.

## Settings

Never put these in a tool's input or in a file you commit.

| Setting | What it is |
| --- | --- |
| `UNIFI_MCP_AUTH_MODE=oauth` | Turns on sign-in with Google |
| `UNIFI_MCP_PUBLIC_URL` | The `https://` address people use to reach runifi |
| `UNIFI_MCP_GOOGLE_CLIENT_ID` | The client ID from Google |
| `UNIFI_MCP_GOOGLE_CLIENT_SECRET` | The client secret from Google |
| `UNIFI_MCP_AUTH_ADMIN_EMAIL` | The first Google account that may sign in |
| `UNIFI_MCP_TOKEN_ENCRYPTION_KEY` | 64 hex digits, from `openssl rand -hex 32`. Don't change it later |
| `UNIFI_MCP_AUTH_SQLITE_PATH` | Where sign-ins are stored. `~/.labby/auth.db` if you don't set it |
| `UNIFI_MCP_AUTH_KEY_PATH` | The key that signs them. `~/.labby/auth-jwt.pem` if you don't set it |
| `UNIFI_MCP_AUTH_ALLOWED_REDIRECT_URIS` | Addresses an app may send people back to after signing in |
| `UNIFI_MCP_AUTH_ACCESS_TOKEN_TTL_SECS` | How long access lasts before the app renews it: 3600 seconds |
| `UNIFI_MCP_AUTH_REFRESH_TOKEN_TTL_SECS` | How long a sign-in lasts: 2592000 seconds, or 30 days |
| `UNIFI_MCP_AUTH_CODE_TTL_SECS` | How long a sign-in may take to finish: 300 seconds |
| `UNIFI_MCP_AUTH_REGISTER_REQUESTS_PER_MINUTE` | How many apps may register a minute: 20 |
| `UNIFI_MCP_AUTH_AUTHORIZE_REQUESTS_PER_MINUTE` | How many sign-ins may start a minute: 60 |

In Docker, set the two paths to `/data/auth.db` and `/data/auth-jwt.pem`. Otherwise all
sign-ins are lost when the container is replaced.

The sign-in itself comes from the `labby-auth` library, at a fixed version. It has more
settings. They all start with `UNIFI_MCP_` too.

## Who gets in

- `runifi mcp`, and a server on `127.0.0.1`, ask for no password or sign-in and check no
  permissions. Never put a proxy in front of them for people you don't trust.
- With a password or sign-in, looking needs `unifi:read` and changing needs
  `unifi:admin`. `UNIFI_MCP_TOKEN` gives both.
- `/health` never asks for a password. It says that runifi runs, and doesn't ask your
  controller.
- Apps find the sign-in pages by themselves: runifi describes them at the standard
  addresses, also under `/mcp/.well-known/`. Apps can register themselves. Let your app
  look them up, and don't type them in.

Use `https://`, and only allow the hosts, websites and accounts you need.

## Update from an older version

The sign-in library now signs with Ed25519. Back up the database and the signing key
before you update, and keep the encryption key the same. If your old key is an RSA key,
use a new path for the new one. People then have to sign in again.

Don't edit the database, and don't delete keys to lock someone out. Use the library's own
account and token controls for that.

If only you use runifi, on one computer, you don't need any of this: use `runifi mcp`.
See [Settings](CONFIG.md) and [Keep it safe](GUARDRAILS.md).
