---
title: "Set up runifi"
created: 2026-05-13
updated: 2027-01-02
status: active
---

# Set up runifi

You need a UniFi controller and Node.js.

## 1. Connect to your controller

Create an API key in UniFi OS: **Settings**, then **Admins & Users**, then **API Keys**.
Give its account no more rights than you need.

Put the address and the key in `~/.unifi-rmcp/.env`. That keeps the key out of your
command history:

```sh
UNIFI_URL=https://unifi.example.com
UNIFI_API_KEY=...
UNIFI_SITE=default
UNIFI_SKIP_TLS_VERIFY=true
```

`unifi.example.com` is an example: use your own address. `UNIFI_SKIP_TLS_VERIFY=true`
accepts a certificate that the controller made itself, which most do. It is safer to give
the controller a trusted certificate and set this to `false`.

Then check that it answers:

```sh
npx -y @dinglebear/runifi --version
npx -y @dinglebear/runifi health --json
```

## 2. Connect your AI app

**On the same computer.** Let the app start `npx` with
`["-y", "@dinglebear/runifi", "mcp"]`. In Claude Code:

```sh
claude mcp add unifi -- npx -y @dinglebear/runifi mcp
```

**Over the network.** Start runifi, here for this computer only:

```sh
UNIFI_MCP_HOST=127.0.0.1 npx -y @dinglebear/runifi serve
curl --fail http://127.0.0.1:40030/health
```

Connect your app to `http://127.0.0.1:40030/mcp`. It must support streamable HTTP. Ask it
to use the `health` tool, which needs no input.

This way, any program on your computer gets in without a password. Never put a proxy in
front of it. To let other computers in, read [Keep it safe](GUARDRAILS.md) and
[Sign-in with Google](OAUTH.md) first.

## 3. When something is wrong

```sh
runifi setup check --json
runifi doctor --json
runifi health --json
```

- `setup check` looks at what is installed on this computer.
- `doctor` checks your settings and the connection. It doesn't read
  `~/.unifi-rmcp/.env`, so set `UNIFI_URL` and `UNIFI_API_KEY` as environment variables
  for it.
- `health` asks your controller, so it needs a working address and key. The `/health`
  address only says that runifi runs.
