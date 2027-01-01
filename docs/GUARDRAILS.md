---
title: "Runifi operational guardrails"
created: 2026-05-13
updated: 2027-01-01
status: active
---

# Runifi operational guardrails

Runifi uses the configured UniFi controller identity for upstream calls. It is not a tenant-isolation boundary or credential broker.

- Keep controller API keys and MCP bearer tokens in protected storage; never print them or submit them as tool arguments.
- Local stdio and HTTP loopback development mode are trusted execution surfaces without MCP scope checks. Do not proxy them to untrusted users.
- On authenticated HTTP, read actions require `unifi:read`; mutating actions require `unifi:admin`. The static bearer token has both scopes. Grant it as administrator access only.
- Keep HTTPS certificate verification enabled where possible. Bind HTTP narrowly; do not use the no-auth environment compatibility overrides on shared listeners.
- Restrict accepted host/origin values and keep the MCP service behind appropriate private networking and authenticated TLS.
- Named tools run through a registered capability and input validation rather than an arbitrary URL. Controller permissions and feature support still determine whether requests succeed.
- Verify scope, target and intent before writes. Read/contract checks must not be described as successful live mutations.

Contract coverage runs without network access. Use [Endpoint verification](unifi_endpoint_verification.md) for the distinction between modeled and live-tested behavior.
