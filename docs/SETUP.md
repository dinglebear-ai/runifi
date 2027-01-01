---
title: "Runifi setup"
created: 2026-05-13
updated: 2027-01-01
status: active
---

# Runifi setup

## Local setup

Create a UniFi API key in the controller with the minimum permissions needed. Supply its controller URL and key via an approved secret store or local environment. Do not put the key into the command history or MCP arguments.

```sh
export UNIFI_URL=https://unifi.example.com
export UNIFI_SITE=default
export UNIFI_SKIP_TLS_VERIFY=false
# Supply UNIFI_API_KEY securely before running commands.
npx -y @dinglebear/runifi --version
npx -y @dinglebear/runifi health --json
```

The example hostname is a placeholder. If a deployment uses a self-signed certificate, establish trust rather than disabling certificate checking where possible.

## MCP clients

For a local stdio client, configure its MCP server with command `npx` and arguments `["-y", "@dinglebear/runifi", "mcp"]`. Supply the controller settings through the client environment. The plugin uses its MCP configuration to supply settings directly; no session hook is required.

For a private loopback HTTP process:

```sh
UNIFI_MCP_HOST=127.0.0.1 npx -y @dinglebear/runifi serve
curl --fail http://127.0.0.1:40030/health
```

Use an MCP client supporting streamable HTTP, with URL `http://127.0.0.1:40030/mcp`. Initialize the session, list tools, and call the named `health` tool with `{}`. The HTTP health route is process liveness, not a controller connection test.

Do not expose this loopback trust mode through a proxy. For authenticated HTTP deployment see [Guardrails](GUARDRAILS.md) and [OAuth](OAUTH.md).

## Verification

```sh
runifi setup check --json
runifi doctor --json
runifi health --json
```

Setup check validates local installation; doctor checks the current configuration and environment. The health CLI call queries UniFi and requires working controller credentials.
