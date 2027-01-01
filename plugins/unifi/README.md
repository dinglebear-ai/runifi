# Runifi client plugin

This plugin exposes the Runifi skill and its existing stdio MCP server. It never
provisions a controller or starts an HTTP daemon and does not need Claude Code
hooks. The shared command, `runifi mcp`, works in Claude Code, Codex and APM with
a Runifi binary already on PATH. On macOS, build Runifi from source and put
the resulting binary on PATH; the npm launcher does not distribute a macOS
binary. Linux x86-64 and Windows x86-64 may obtain Runifi from the npm package
`@dinglebear/runifi`.

Configure the controller through the Runifi configuration file or inherited
`UNIFI_*` environment variables. Keep API keys out of plugin manifests. Use
`runifi setup check --json` to inspect the configuration before connecting.
For a remote gateway use the separately configured HTTP connector rather than
this local stdio launcher.

- Claude Code from local checkout: `claude --plugin-dir ./plugins/unifi`.
- Codex and Claude through APM: `apm install -g dinglebear-ai/runifi/plugins/unifi`.
  This installs skill files and the stdio MCP registration, not the binary.
- For a manual Codex registration: `codex mcp add unifi -- runifi mcp`.
  Copy the skill to `~/.agents/skills/unifi/` if needed. Avoid duplicate MCP
  registrations.

The versionless native plugin manifests retain their existing identifiers
(`unifi` in Claude and `rustifi` in Codex). The Agent Plugins portable manifest
and APM package use `unifi`.

The root `skills/unifi/` is canonical. The APM skill copy is kept synchronized
by the layout validator. Run `bash scripts/validate-plugin-layout.sh` from the
repo root to validate package files.
