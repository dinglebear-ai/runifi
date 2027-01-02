---
title: "Keep runifi safe"
created: 2026-05-13
updated: 2027-01-02
status: active
---

# Keep runifi safe

runifi talks to UniFi with your API key. Whoever can use runifi can do what that key can
do. It doesn't keep several people's networks apart, and it doesn't hand out keys.

- Keep API keys and passwords in a safe place. Never print them, and never pass them as
  input to a tool.
- `runifi mcp`, and a server on `127.0.0.1`, check no password and no permissions, even
  if `UNIFI_MCP_TOKEN` is set. Never put a proxy in front of them for people you don't
  trust.
- On a server with a password or sign-in, looking needs `unifi:read` and changing needs
  `unifi:admin`. The password in `UNIFI_MCP_TOKEN` gives both, so only give it to people
  who may change your network.
- Check your controller's certificate if you can: give it a trusted one and set
  `UNIFI_SKIP_TLS_VERIFY=false`.
- Let runifi listen on as few networks as possible. Never use `UNIFI_MCP_NO_AUTH` or
  `UNIFI_NOAUTH` on a server that others can reach directly.
- Only allow the hosts and websites you need. Keep runifi on a private network, behind a
  proxy with TLS that asks for a password.
- The tools can only call UniFi addresses that runifi knows, not any address. Whether a
  call works still depends on your key's rights and on your controller.
- Before a change, check the site, the device and what will change. A passed check of the
  reading tools doesn't prove that a change works.

Most checks of the API run without a network. [Endpoint checks](unifi_endpoint_verification.md)
explains the difference between "the address is right" and "it was tried for real".
