![Runifi](https://raw.githubusercontent.com/dinglebear-ai/runifi/main/assets/brand/banner.png)

# runifi

Lets your AI app check and manage your UniFi network: devices, Wi-Fi, firewall and health.

Ask your assistant "who is on my Wi-Fi?", "why does my laptop keep dropping off?" or
"is anything wrong with the network?". It looks the answer up in your UniFi controller,
the box or program that runs your UniFi network. You can ask the same things by hand
with the `runifi` command.

runifi is an MCP server: a program that gives an AI app new tools. MCP is the standard
that apps such as Claude and Codex use to talk to them.

**It can also change your network.** 173 of its 369 tools do, for example by blocking a
device or changing a firewall rule. Read [Keep it safe](#keep-it-safe) before you let an
assistant use those.

You need a UniFi controller and an API key for it. runifi does not replace UniFi's own
web page.

## Contents

- [Install it](#install-it)
- [Try it](#try-it)
- [Connect it to your AI app](#connect-it-to-your-ai-app)
- [What it can do](#what-it-can-do)
- [Use the command line](#use-the-command-line)
- [Settings](#settings)
- [Who can use it](#who-can-use-it)
- [Keep it safe](#keep-it-safe)
- [Run it with Docker](#run-it-with-docker)
- [When something goes wrong](#when-something-goes-wrong)
- [How it works](#how-it-works)
- [Work on the code](#work-on-the-code)
- [Names](#names)
- [Related servers](#related-servers)
- [More docs](#more-docs)
- [License](#license)

## Install it

Pick one way. If you have Node.js, `npx` is the quickest: it downloads runifi and runs
it.

| Way | Command | Good for |
|---|---|---|
| npx | `npx -y @dinglebear/runifi --help` | Trying it out, and AI apps on your own computer |
| Install script | `curl -fsSL https://raw.githubusercontent.com/dinglebear-ai/runifi/main/scripts/install.sh \| bash` | A computer without Node.js |
| Docker | `docker compose -f docker-compose.prod.yml up -d` | One server that several apps share. See [Run it with Docker](#run-it-with-docker) |
| From source | `cargo build --release` | Working on the code |
| Claude Code plugin | `claude --plugin-dir ./plugins/unifi` | Trying the plugin from a copy of this repo. See [Use the plugin](#use-the-plugin) |

The ready-made downloads work on Linux (x64), Windows (x64) and Macs with Apple Silicon.
Older releases may not have the Mac download. Build those from source.

The install script puts `runifi` in `~/.local/bin`. Set `INSTALL_DIR` to use another
folder, and `UNIFI_RMCP_VERSION` to pick a release. On Windows it needs a Unix shell
such as Git Bash. Both the script and npx compare the download with its checksum.

### Build it from source

You need Rust 1.99.1 or newer.

```bash
git clone https://github.com/dinglebear-ai/runifi
cd runifi
cargo build --release
./target/release/runifi --help
```

## Try it

### 1. Create an API key

In UniFi OS, open **Settings**, then **Admins & Users**, then **API Keys**. Create a
key and copy it. The key can do what its UniFi account can do, so give that account no
more rights than you need.

### 2. Say where your controller is

```bash
export UNIFI_URL=https://unifi.local
export UNIFI_API_KEY=...
```

Most controllers use a certificate they made themselves, so runifi doesn't check it. If
yours has a trusted one, also set `UNIFI_SKIP_TLS_VERIFY=false`.

Set `UNIFI_LEGACY=true` only for an older controller without UniFi OS, often on port
`8443`.

### 3. Ask how the network is doing

```bash
npx -y @dinglebear/runifi health --json
npx -y @dinglebear/runifi clients
```

Both only read.

## Connect it to your AI app

There are 2 ways to connect:

- **On the same computer (stdio).** The app starts runifi itself and talks to it
  directly. This is the simplest way.
- **Over the network (HTTP).** You start runifi once, and one or more apps connect to
  its address.

### Claude Code, on the same computer

```bash
claude mcp add unifi \
  -e UNIFI_URL=https://unifi.local \
  -e UNIFI_API_KEY=... \
  -- npx -y @dinglebear/runifi mcp
```

Or put it in a project's `.mcp.json`. Don't commit that file with a real key in it:

```json
{
  "mcpServers": {
    "unifi": {
      "command": "npx",
      "args": ["-y", "@dinglebear/runifi", "mcp"],
      "env": {
        "UNIFI_URL": "https://unifi.local",
        "UNIFI_API_KEY": "...",
        "UNIFI_SITE": "default",
        "UNIFI_SKIP_TLS_VERIFY": "true"
      }
    }
  }
}
```

### Claude Code, over the network

Start runifi first. This version only answers apps on the same computer, and needs no
password:

```bash
UNIFI_MCP_HOST=127.0.0.1 npx -y @dinglebear/runifi serve
```

Check that it runs, then connect to it:

```bash
curl -sf http://127.0.0.1:40030/health
claude mcp add --transport http unifi http://127.0.0.1:40030/mcp
```

If runifi asks for a password, send it along:

```json
{
  "mcpServers": {
    "unifi": {
      "type": "http",
      "url": "http://127.0.0.1:40030/mcp",
      "headers": {
        "Authorization": "Bearer ${UNIFI_MCP_TOKEN}"
      }
    }
  }
}
```

### Codex

```bash
codex mcp add unifi -- npx -y @dinglebear/runifi mcp
```

Or in Codex's `config.toml`:

```toml
[mcp_servers.unifi]
command = "npx"
args = ["-y", "@dinglebear/runifi", "mcp"]
```

Codex doesn't pass all your environment variables on. The simplest way is to put
`UNIFI_URL` and `UNIFI_API_KEY` in `~/.unifi-rmcp/.env`, which runifi reads itself.

### Other apps

Most apps accept settings like these, with runifi installed on your computer:

```json
{
  "command": "runifi",
  "args": ["mcp"],
  "env": {
    "UNIFI_URL": "https://unifi.local",
    "UNIFI_API_KEY": "..."
  }
}
```

To share one runifi between several apps, you can also add it to
[Labby](https://github.com/dinglebear-ai/labby) as an HTTP server.

### Use the plugin

The plugin adds the tools, and a skill that teaches your assistant to use them well. It
needs `runifi` on your `PATH`. After a build, `./target/release/runifi setup install`
puts it in `~/.local/bin`.

- Claude Code, from a copy of this repo: `claude --plugin-dir ./plugins/unifi`
- Claude Code and Codex, with [APM](https://github.com/microsoft/apm):
  `apm install -g dinglebear-ai/runifi/plugins/unifi`

Use the plugin or add the server by hand, not both, or you get every tool twice. The
[plugin's README](https://github.com/dinglebear-ai/runifi/blob/main/plugins/unifi/README.md) has more.

### Without an app

You can call a tool by hand to see what it returns:

```bash
curl -s -X POST http://127.0.0.1:40030/mcp \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"health","arguments":{}}}'
```

## What it can do

There is one tool for each thing UniFi can do, 369 in all:

| Tools | How many | Of those, change something |
|---|---:|---:|
| `official_*` | 84 | 40 |
| `unifi_*` | 271 | 133 |
| Everyday tools | 8 | 0 |
| Combined tools | 5 | 0 |
| Wi-Fi history | 1 | 0 |
| **Total** | **369** | **173** |

Each tool tells your app what it needs, and whether it only reads or also changes
something.

### Tools you will use most

| Tool | What you get | What it needs |
|---|---|---|
| `clients` | Everything that is connected, by cable or Wi-Fi | |
| `devices` | Access points, switches and gateways | |
| `wlans` | Your Wi-Fi networks and their settings | |
| `health` | How the site, internet connection and Wi-Fi are doing | |
| `alarms` | Alarms | |
| `events` | What happened lately | Can take `limit` |
| `sysinfo` | Details of the controller | |
| `me` | The UniFi account behind the API key | |
| `unifi_get_client_wifi_details` | How good one device's Wi-Fi is now | `client_mac` |
| `unifi_get_client_stats` | How it was before | `client_id`. Can take `granularity`, `duration`, `start`, `end` |
| `get_client_rf_history` | Both together, with its comings and goings and the radio of its access point | One of `client_id`, `client_mac`, `ip`. Can take a time range, `granularity` and an access point |

`granularity` is `5minutes`, `hourly`, `daily` or `monthly`.

`get_client_rf_history` says where each number came from. If the controller has no
number, you get none, not a guess. It reads at most 10,000 events and warns you when it
gets there. To see who was on Wi-Fi when, use this tool: UniFi's `/stat/session` only
covers guests who signed in on a hotspot page.

### The other tools

| Tools | What they use | Good to know |
|---|---|---|
| `official_*` | UniFi's documented web API (Network Integration API) | Most need a `siteId`: the long ID of your site. `official_list_sites` shows it |
| `unifi_*` | What UniFi's own web page uses | Not documented by UniFi, so an update can change it |
| `list_clients`, `list_devices`, `list_networks`, `list_wifi`, `get_system_info` | Either one | They use the documented API when you pass `siteId` or `prefer="official"` |

There is also an older tool, `unifi`, that takes the name of the action:
`unifi(action=..., params=...)`. It still works for apps that were set up with it, but
it is no longer listed. Use the separate tools for anything new.

runifi also offers a ready-made prompt, `network_summary`, that asks for an overview of
the network. Apps can read the description of every tool at
`unifi://schema/mcp-tool`.

[API coverage](https://github.com/dinglebear-ai/runifi/blob/main/docs/unifi_api_coverage.md) lists what is covered, and
[how it is checked](https://github.com/dinglebear-ai/runifi/blob/main/docs/unifi_endpoint_verification.md) says how sure we are of it.

## Use the command line

```bash
runifi clients [--json]                 # everything that is connected
runifi devices [--json]                 # access points, switches and gateways
runifi wlans [--json]                   # Wi-Fi networks
runifi health [--json]                  # how the network is doing
runifi alarms [--json]
runifi events [--limit N] [--json]      # what happened lately
runifi sysinfo [--json]                 # details of the controller
runifi me [--json]                      # the account behind the API key

runifi serve                            # start the server on port 40030
runifi mcp                              # for an app that starts runifi itself (stdio)
runifi doctor [--json]                  # check your settings and the connection
runifi setup check [--json]             # look only: is everything in place?
runifi setup repair [--json]            # create the settings folder and file
runifi setup install                    # copy runifi into ~/.local/bin
runifi setup plugin-hook [--no-repair] [--json]
```

Every other tool is a command too. Give it what it needs with `--param`, or
`--body-json` for a longer piece of JSON:

```bash
runifi official_list_clients --param siteId=<uuid> --json
runifi list_clients --param siteId=<uuid> --json
runifi official_create_network --param siteId=<uuid> --body-json '{"name":"IoT"}' --json
```

The last one changes your network. The command line doesn't ask whether you are sure.

`setup plugin-hook` is left from an older plugin. It copies runifi into `~/.local/bin`,
runs the check, and repairs if that is needed. With `--no-repair` it only looks.

## Settings

runifi reads its settings from environment variables. To keep them in a file, put them
in `~/.unifi-rmcp/.env`, or `/data/.env` in a container, one `NAME=value` per line. A
variable that is already set wins over that file.

Settings can also go in a `config.toml` in the folder you start runifi from.
Environment variables and the `.env` file win over it. See
[`config.example.toml`](https://github.com/dinglebear-ai/runifi/blob/main/config.example.toml) and [the settings page](https://github.com/dinglebear-ai/runifi/blob/main/docs/CONFIG.md).

### UniFi

| Setting | Default | What it is |
|---|---|---|
| `UNIFI_URL` | empty | The address of your controller, such as `https://unifi.local` |
| `UNIFI_API_KEY` | empty | The API key from step 1 |
| `UNIFI_SITE` | `default` | The site to look at, if you have more than one |
| `UNIFI_SKIP_TLS_VERIFY` | `true` | `true` accepts any certificate. Set it to `false` if your controller has a trusted one |
| `UNIFI_LEGACY` | `false` | `true` for an older controller without UniFi OS |
| `UNIFI_SITE_ID` | empty | The long site ID. Only the live tests read it. Tools take `siteId` instead |

### The server

These matter when you run `runifi serve`.

| Setting | Default | What it is |
|---|---|---|
| `UNIFI_MCP_HOST` | `0.0.0.0` | Where it listens. `0.0.0.0` is every network, `127.0.0.1` is only this computer |
| `UNIFI_MCP_PORT` | `40030` | The port it listens on |
| `UNIFI_MCP_TOKEN` | empty | The password apps must send to use runifi |
| `UNIFI_MCP_NO_AUTH` | `false` | `true` turns the password check off |
| `UNIFI_MCP_DISABLE_HTTP_AUTH` | `false` | An older name for `UNIFI_MCP_NO_AUTH` |
| `UNIFI_NOAUTH` | `false` | `true` lets runifi start on a network without a password. See [Who can use it](#who-can-use-it) |
| `UNIFI_MCP_ALLOWED_HOSTS` | empty | The names or addresses other computers use to reach runifi, separated by commas, such as `192.168.1.5,myserver`. Without it only `localhost` and the public address work |
| `UNIFI_MCP_ALLOWED_ORIGINS` | empty | Extra websites that may call runifi from a browser, separated by commas |
| `UNIFI_MCP_HOME` | `~/.unifi-rmcp` | Another settings folder. Only `runifi setup` reads it |
| `RUST_LOG` | `info` for the server, `warn` otherwise | How much runifi writes to its log |

### Sign-in with Google

These matter when you set `UNIFI_MCP_AUTH_MODE=oauth`. The [sign-in page](https://github.com/dinglebear-ai/runifi/blob/main/docs/OAUTH.md)
has the steps and more settings.

| Setting | Default | What it is |
|---|---|---|
| `UNIFI_MCP_AUTH_MODE` | `bearer` | `oauth` turns on sign-in with Google |
| `UNIFI_MCP_PUBLIC_URL` | empty | The address people use to reach runifi |
| `UNIFI_MCP_GOOGLE_CLIENT_ID` | empty | The client ID from Google |
| `UNIFI_MCP_GOOGLE_CLIENT_SECRET` | empty | The client secret from Google |
| `UNIFI_MCP_TOKEN_ENCRYPTION_KEY` | empty | Required. 64 hex digits: create them with `openssl rand -hex 32`, store them with your secrets and don't change them |
| `UNIFI_MCP_AUTH_ADMIN_EMAIL` | empty | The first Google account that may sign in |
| `UNIFI_MCP_AUTH_SQLITE_PATH` | `auth.db` in `~/.unifi-rmcp`, or `/data` in Docker | Where sign-ins are stored |
| `UNIFI_MCP_AUTH_KEY_PATH` | `auth-jwt.pem` in the same folder | The key that signs them |

### npm package

You only need these to test the package itself.

| Setting | What it does |
|---|---|
| `UNIFI_RMCP_SKIP_DOWNLOAD=1` | Skips the download during install |
| `UNIFI_RMCP_VERSION` or `UNIFI_RMCP_BINARY_VERSION` | Picks the release to download |
| `UNIFI_RMCP_REPO` | Downloads from another GitHub repo |
| `UNIFI_RMCP_RELEASE_BASE_URL` | Downloads from another address |

## Who can use it

Anyone who can reach runifi can see your network, and may be able to change it. Decide
who that is:

| How you run it | Who gets in |
|---|---|
| `runifi mcp` | The app that started it. It runs as you |
| `UNIFI_MCP_HOST=127.0.0.1` | Any program on this computer, without a password. This is so even if you set `UNIFI_MCP_TOKEN` |
| `UNIFI_MCP_TOKEN` is set | Apps that send the header `Authorization: Bearer <token>` |
| `UNIFI_MCP_AUTH_MODE=oauth` | People who sign in with an allowed Google account, and apps that send `UNIFI_MCP_TOKEN` |
| `UNIFI_NOAUTH=true` and `UNIFI_MCP_NO_AUTH=true` | Everyone who can reach it. Only do this behind a proxy that asks for a password itself |

runifi listens on every network unless you set `UNIFI_MCP_HOST`. It won't start that way
without `UNIFI_MCP_TOKEN`, and sign-in with Google needs that token too.
`UNIFI_NOAUTH=true` lets it start without one, but every call is then refused until you
also set `UNIFI_MCP_NO_AUTH=true`.

With a password or sign-in there are 2 permissions. `unifi:read` is enough to look.
Anything that changes your network needs `unifi:admin`, which also allows looking.
`UNIFI_MCP_TOKEN` gives both, so treat it like an admin password. On your own computer
without a password, nothing is checked.

## Keep it safe

- There is no undo. A tool that changes something changes your real network at once.
  Check the site, the device and the change before you say yes.
- When you change a record, read it first. UniFi may reset what you leave out.
- Keep API keys and passwords in environment variables, the `.env` file or your AI
  app's secret storage. Never pass them as input to a tool.
- UniFi decides what the API key may do. Use an account with no more rights than you
  need.
- Before you open runifi to other computers, set a password and put a reverse proxy with
  TLS (an `https://` address) in front of it. Never put a proxy in front of a runifi that
  listens on `127.0.0.1`: everyone who reaches the proxy gets in without a password.

runifi only calls the addresses it knows. It doesn't pass on calls to others, hand out
keys, or keep several people's networks apart.

## Run it with Docker

You need the files of this repo and Docker.

1. Copy `.env.example` to `.env`. Set `UNIFI_URL`, `UNIFI_API_KEY` and a long random
   `UNIFI_MCP_TOKEN`: `openssl rand -hex 32` makes one.
2. Create the Docker network once:

   ```bash
   docker network create unifi-rmcp
   ```

3. Start it:

   ```bash
   docker compose -f docker-compose.prod.yml up -d
   curl -sf http://127.0.0.1:40030/health
   ```

Other computers on your network can reach the container on port `40030`, with the token.
First add the address they use to `UNIFI_MCP_ALLOWED_HOSTS` in `.env`, such as
`192.168.1.5`, or runifi refuses them.

In `.env`, `UNIFI_MCP_PORT` changes the port on your computer, and `DOCKER_NETWORK` the
Docker network it joins, which is `unifi-rmcp` unless you change it.

Its data is in `~/.unifi-rmcp` on your computer. The container makes user and group 1000
the owner of that folder.

`/health` says that runifi runs. It doesn't check your controller. Use `runifi health`
or the `health` tool for that.

`docker compose up -d` builds the image from your copy of the code instead.

## When something goes wrong

Start with `runifi doctor`. It checks your settings and the connection, and says what to
fix.

| What you see | Why | What to do |
|---|---|---|
| `UNIFI_URL` or `UNIFI_API_KEY` is missing | runifi doesn't know your controller | Set it as an environment variable or in `~/.unifi-rmcp/.env` |
| A certificate or TLS error | The controller uses a certificate it made itself | Set `UNIFI_SKIP_TLS_VERIFY=true`, or give the controller a trusted certificate |
| Nothing is found on an older controller | It has no UniFi OS | Set `UNIFI_LEGACY=true` |
| `Refusing to bind MCP server...` | runifi won't start without a password | Set `UNIFI_MCP_TOKEN`, or `UNIFI_MCP_HOST=127.0.0.1` for this computer only |
| `missing bearer token` or `invalid bearer token` from `/mcp` | The password is missing or wrong | Compare `UNIFI_MCP_TOKEN` with the header your app sends |
| `Host header is not allowed` | You use a name or address that runifi doesn't know | Add it to `UNIFI_MCP_ALLOWED_HOSTS` |
| Your app hangs or reports broken JSON | It started the HTTP server instead | Make the app run `runifi mcp`, not `runifi` |
| A tool asks for `siteId` | `official_*` tools need the long ID of your site | Look it up with `official_list_sites`, then pass `--param siteId=<uuid>`, or `siteId` in the tool |
| A change is refused | The sign-in may only look | Use a token or sign-in with `unifi:admin`, and check the rights of the UniFi account |

## How it works

```text
Capabilities   (crates/unifi/src/capabilities.rs)   official/internal/hybrid registry
      |
UnifiClient    (crates/unifi/src/api.rs, client.rs) HTTP path families and transport
      |
UnifiService   (crates/unifi/src/service.rs)        action execution boundary
      |
MCP shim       (src/mcp/tools.rs)                   JSON args -> service -> Value
CLI shim       (src/cli.rs)                         argv -> service -> stdout
```

The list of capabilities decides everything: each entry becomes a tool and a command. To
see what exists, look there first. [The full list](https://github.com/dinglebear-ai/runifi/blob/main/docs/INVENTORY.md) says which folder
holds what.

The server answers at `/mcp`, where AI apps connect, and `/health`, which never needs a
password. UniFi already has a web page and a web API, so runifi adds neither.

## Work on the code

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
cargo build --release
npm --prefix packages/unifi-rmcp run check
just validate-plugin
cargo run -p xtask -- verify-api-endpoints --mode contract
```

The last one checks every address without a network. To try the reading tools against a
real controller:

```bash
UNIFI_URL=https://<gateway> \
UNIFI_API_KEY=<network-api-key> \
UNIFI_SITE=default \
UNIFI_SITE_ID=<official-site-uuid> \
UNIFI_SKIP_TLS_VERIFY=true \
cargo run -p xtask -- verify-api-endpoints --mode safe_live
```

These settings are only for that check: `UNIFI_ALLOW_INSECURE_TLS`, `UNIFI_RESOLVE_IP`,
`UNIFI_VERIFY_TIMEOUT_SECS`, `UNIFI_VERIFY_RATE_LIMIT_MS`, `UNIFI_VERIFY_MAX_REQUESTS`
and `UNIFI_VERIFY_UNVERIFIED_INTERNAL`.

The repo holds 3 Rust packages: `unifi-rmcp`, which is the program, `crates/unifi`, the
part that talks to UniFi, and `xtask`, which holds helper commands. RMCP is fixed at
3.17.1 and Rust at 1.99.1. Kache keeps build results between runs on `main` on our own
Linux runners. Pull requests use the normal Cargo cache without any passwords, so a
green pull request says nothing about Kache.

### Files that change together

- `Cargo.toml`, `Cargo.lock`, `packages/unifi-rmcp/package.json`,
  `.release-please-manifest.json` and `server.json` must have the same version.
- A GitHub release holds the program that the npm package downloads. Docker images are
  at `ghcr.io/dinglebear-ai/runifi`.
- Both plugins start `runifi mcp`. Keep passwords out of their files.
- `plugins/unifi/` has no hooks. `scripts/validate-plugin-layout.sh` and
  `tests/setup_cli.rs` fail if a `hooks/` folder or a `hooks` key comes back.
- This README is written by hand and copied into the npm package: run
  `node packages/unifi-rmcp/scripts/sync-readme.js` after you change it.

## Names

The project has a few names, on purpose:

| What | Name |
|---|---|
| Repository | `dinglebear-ai/runifi` |
| Command | `runifi` |
| npm package | `@dinglebear/runifi`, with the commands `runifi` and `unifi-rmcp` |
| Rust package | `unifi-rmcp` |
| MCP registry | `ai.dinglebear/runifi` |
| Settings folder | `~/.unifi-rmcp`, or `/data` in containers |
| Settings | `UNIFI_*`, `UNIFI_MCP_*`, and `UNIFI_RMCP_*` for the npm package |


## Related servers

More MCP servers from Dinglebear:

- [labby](https://github.com/dinglebear-ai/labby): puts all your MCP servers behind one address.
- [rapprise](https://github.com/dinglebear-ai/rapprise): sends notifications through Apprise, to Slack, email, Telegram and many more.
- [rgotify](https://github.com/dinglebear-ai/rgotify): sends push notifications through Gotify.
- [rtailscale](https://github.com/dinglebear-ai/rtailscale): manages the devices, users and keys of a Tailscale network.
- [unraid](https://github.com/dinglebear-ai/unraid): looks after an Unraid server.
- [rarcane](https://github.com/dinglebear-ai/rarcane): manages Docker containers through Arcane.
- [synapse](https://github.com/dinglebear-ai/synapse): looks after Docker and files on several computers over SSH.
- [yarr](https://github.com/dinglebear-ai/yarr): works with Sonarr, Radarr, Prowlarr, Plex and other media apps.
- [ytdl-rmcp](https://github.com/dinglebear-ai/rytdl): downloads videos and their details.
- [cortex](https://github.com/dinglebear-ai/cortex): collects and searches the logs of your computers.
- [axon](https://github.com/dinglebear-ai/axon): reads websites and searches what it found.
- [lumen](https://github.com/dinglebear-ai/lumen): searches code by meaning, on your own computer.
- [soma](https://github.com/dinglebear-ai/soma): the base for building servers like these.

## More docs

- [All docs](https://github.com/dinglebear-ai/runifi/blob/main/docs/README.md)
- [Setup](https://github.com/dinglebear-ai/runifi/blob/main/docs/SETUP.md), step by step.
- [Sign-in with Google](https://github.com/dinglebear-ai/runifi/blob/main/docs/OAUTH.md).
- [API coverage](https://github.com/dinglebear-ai/runifi/blob/main/docs/unifi_api_coverage.md): what runifi can reach in UniFi.
- [How that is checked](https://github.com/dinglebear-ai/runifi/blob/main/docs/unifi_endpoint_verification.md).
- [The skill](https://github.com/dinglebear-ai/runifi/blob/main/plugins/unifi/skills/unifi/SKILL.md) that teaches an assistant to use it.

## License

The parts written by Dinglebear are licensed under [AGPL-3.0-only](https://github.com/dinglebear-ai/runifi/blob/main/LICENSE). If your
organization needs other terms, you can get a separate commercial license. Code from
others keeps its own license. See
[LICENSING.md](https://github.com/dinglebear-ai/runifi/blob/main/LICENSING.md).
