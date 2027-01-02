# UniFi plugin

This plugin gives your AI app the runifi tools, and a skill that teaches it to use them
well. It works in Claude Code, Codex and APM.

It needs the `runifi` command on your `PATH`, which it starts with `runifi mcp`. Get it
from a [release](https://github.com/dinglebear-ai/runifi/releases) or the npm package
`@dinglebear/runifi`, for Macs with Apple Silicon, Linux (x64) and Windows (x64).

Say where your controller is with `UNIFI_*` environment variables or in
`~/.unifi-rmcp/.env`. Keep API keys out of the plugin's own files. To check what is
installed, run `runifi setup check --json`.

- **Claude Code, from a copy of this repo:** `claude --plugin-dir ./plugins/unifi`.
- **Claude Code and Codex, with APM:**
  `apm install -g dinglebear-ai/runifi/plugins/unifi`. This adds the skill and the
  server to your app. It doesn't install `runifi` itself.
- **Codex, by hand:** `codex mcp add unifi -- runifi mcp`. If you want the skill too,
  copy it to `~/.agents/skills/unifi/`.

Use one of these, or you get every tool twice. To use a runifi on another computer, don't
use this plugin: connect your app to its address instead.

The plugin installs nothing, starts no server in the background and has no hooks.

## For people who change it

The plugin is called `unifi` in Claude, `rustifi` in Codex, and `unifi` in the Agent
Plugins and APM files. Keep those names. The Claude and Codex files have no version, on
purpose.

Change the skill in `skills/unifi/`, and copy it to `.apm/skills/unifi/`. From the top
folder of the repo, `bash scripts/validate-plugin-layout.sh` checks that both are the same
and that the files are right.
