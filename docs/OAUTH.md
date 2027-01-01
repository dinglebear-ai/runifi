---
title: "Runifi HTTP authentication and OAuth"
created: 2026-05-13
updated: 2027-01-01
status: active
---

# Runifi HTTP authentication and OAuth

Runifi supports static bearer authentication and Google OAuth using the pinned `lab-auth` library. The HTTP `/health` route is unauthenticated process liveness; it does not query the controller.

## Trust boundaries

- Stdio and IPv4 loopback development mode bypass MCP authentication and scope checks. Do not expose them via a reverse proxy to untrusted users.
- Authenticated HTTP expects `unifi:read` for reads and `unifi:admin` for mutations. A static token carries both scopes.
- OAuth configuration comes from the `UNIFI_MCP_*` environment through the library's builder, not solely the local `[mcp.auth]` struct. The configured public URL is the external issuer/resource origin; register the exact callback shown by the running server.
- The current HTTP router mounts lab-auth OAuth routes, including dynamic registration when enabled, and MCP-prefixed discovery aliases. Clients should use published discovery metadata instead of hardcoded endpoints.

## OAuth settings

Supply through protected service configuration, never through tool arguments or tracked files.

| Setting | Purpose |
| --- | --- |
| `UNIFI_MCP_AUTH_MODE=oauth` | Select OAuth mode |
| `UNIFI_MCP_PUBLIC_URL` | External HTTPS base URL |
| `UNIFI_MCP_GOOGLE_CLIENT_ID` | Google OAuth application client ID |
| `UNIFI_MCP_GOOGLE_CLIENT_SECRET` | Google OAuth application secret |
| `UNIFI_MCP_AUTH_ADMIN_EMAIL` | Bootstrap administrator email |
| `UNIFI_MCP_TOKEN_ENCRYPTION_KEY` | Stable 32-byte encryption key, hex encoded |
| `UNIFI_MCP_AUTH_SQLITE_PATH` | Persistent authentication database path |
| `UNIFI_MCP_AUTH_KEY_PATH` | Persistent signing key path |

Consult the pinned auth library for additional settings, allowed redirect URIs, and token lifecycle rules. Use HTTPS, tightly scoped allowed hosts/origins, and an approved Google account allowlist. Validate the actual bind/auth mode and discovery with a test client; do not assume an OAuth-only network listener is supported merely because OAuth initialization succeeds.

## Migration

The auth library uses Ed25519 signing. Back up the database and signing key securely before an upgrade; keep the encryption key stable. When moving from RSA, use a separate key path and plan for clients to sign in again. Do not edit the auth database directly or delete keys as an ad hoc revocation procedure. Use the supported account and token lifecycle controls of the pinned auth library.

For a local-only process that needs no browser login, use stdio or an explicitly private loopback listener. See [Configuration](CONFIG.md) and [Guardrails](GUARDRAILS.md).
