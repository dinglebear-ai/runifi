#!/usr/bin/env bash
# check-version-sync.sh — verify every version-bearing file in the repo agrees.
#
# Canonical fleet copy. Derived from yarr's variant, with the hardcoded
# packages/<name>/package.json generalized to a glob so one script works in
# every repo. Exits non-zero when versions disagree.
#
# Usage: check-version-sync.sh [PROJECT_DIR]
set -euo pipefail

PROJECT_DIR="${1:-.}"
cd "$PROJECT_DIR"

versions=()
files_checked=()

add_json_version() { # path
  [ -f "$1" ] || return 0
  local v
  v=$(python3 -c "import json,sys; print(json.load(open(sys.argv[1])).get('version',''))" "$1" 2>/dev/null) || return 0
  [ -n "$v" ] && versions+=("$1=$v") && files_checked+=("$1")
  return 0
}

add_toml_version() { # path
  [ -f "$1" ] || return 0
  local v
  v=$(grep -m1 '^version' "$1" | sed 's/.*"\(.*\)".*/\1/')
  [ -n "$v" ] && versions+=("$1=$v") && files_checked+=("$1")
  return 0
}

add_toml_version "Cargo.toml"
add_toml_version "pyproject.toml"
add_json_version "package.json"

# Every npm workspace member, rather than one hardcoded path.
for pkg in packages/*/package.json; do
  [ -e "$pkg" ] && add_json_version "$pkg"
done

add_json_version ".claude-plugin/plugin.json"
add_json_version ".codex-plugin/plugin.json"
add_json_version "gemini-extension.json"
add_json_version "mcpb/manifest.json"

# server.json carries the version in several places: top level, each entry in
# packages[], the publisher-provided buildInfo, and the composite
# distribution.npm ("<name>@<version>"). Check them all — a partial check is
# what let one repo sit seven releases out of sync while reporting OK.
if [ -f "server.json" ]; then
  while IFS= read -r line; do
    [ -n "$line" ] && versions+=("$line")
  done < <(python3 - <<'PY'
import json, re
try:
    d = json.load(open("server.json"))
except Exception:
    raise SystemExit(0)
if d.get("version"):
    print(f"server.json version={d['version']}")
for i, p in enumerate(d.get("packages") or []):
    if p.get("version"):
        print(f"server.json packages[{i}].version={p['version']}")
assert d.get("name") == "ai.dinglebear/runifi", d.get("name")
packages = d.get("packages") or []
npm_packages = [p for p in packages if p.get("registryType") == "npm"]
assert len(npm_packages) == 1, npm_packages
assert npm_packages[0].get("identifier") == "@dinglebear/runifi", npm_packages[0]
meta = (d.get("_meta") or {}).get("io.modelcontextprotocol.registry/publisher-provided") or {}
assert meta.get("namespace") == "ai.dinglebear", meta
assert meta.get("dnsDomain") == "dinglebear.ai", meta
assert (meta.get("distribution") or {}).get("nodePackage") == "@dinglebear/runifi", meta
bi = meta.get("buildInfo") or {}
if bi.get("version"):
    print(f"server.json buildInfo.version={bi['version']}")
npm = (meta.get("distribution") or {}).get("npm")
if npm and "@" in npm:
    print(f"server.json distribution.npm={npm.rsplit('@', 1)[1]}")
PY
)
  files_checked+=("server.json")
fi

# Check release metadata which neither the version-bearing JSON collector nor
# the existing Cargo.toml check can validate. Python errors must fail the job.
python3 - <<'PY_VERSION'
import json, re
from pathlib import Path

cargo = Path("Cargo.toml").read_text()
canonical = re.search(r'^version = "([^"]+)"', cargo, re.M).group(1)
manifest = json.loads(Path(".release-please-manifest.json").read_text())
assert manifest["."] == canonical, "release manifest version mismatch"
pkg = json.loads(Path("packages/unifi-rmcp/package.json").read_text())
assert pkg["version"] == pkg["binaryVersion"] == canonical, "npm binary version mismatch"
apm = Path("plugins/unifi/apm.yml").read_text()
assert re.search(r'^version: ([^ #\n]+)', apm, re.M).group(1) == canonical, "APM version mismatch"
lock = Path("Cargo.lock").read_text()
for name in ("unifi", "unifi-rmcp", "xtask"):
    pattern = r'^name = "' + name + r'"\nversion = "([^"]+)"'
    assert re.search(pattern, lock, re.M).group(1) == canonical, f"Cargo.lock {name} version mismatch"
meta = json.loads(Path("server.json").read_text())["_meta"]["io.modelcontextprotocol.registry/publisher-provided"]
assert meta["distribution"]["npm"] == pkg["name"] + "@" + canonical, "registry distribution version mismatch"
assert meta["buildInfo"]["version"] == canonical, "registry buildInfo version mismatch"
PY_VERSION

if [ ${#versions[@]} -eq 0 ]; then
  echo "[version-sync] No version-bearing files found — skipping"
  exit 0
fi

canonical=""
mismatch=0
for entry in "${versions[@]}"; do
  ver="${entry##*=}"
  if [ -z "$canonical" ]; then
    canonical="$ver"
  elif [ "$ver" != "$canonical" ]; then
    mismatch=1
  fi
done

if [ "$mismatch" -eq 1 ]; then
  echo "[version-sync] FAIL — versions are out of sync:"
  for entry in "${versions[@]}"; do
    file="${entry%%=*}"
    ver="${entry##*=}"
    marker=" "
    [ "$ver" != "$canonical" ] && marker="!"
    echo "  $marker $file: $ver"
  done
  echo ""
  echo "All version-bearing files must have the same version."
  echo "Files checked: ${files_checked[*]}"
  exit 1
fi

if [ -f "CHANGELOG.md" ]; then
  if ! grep -qF "$canonical" CHANGELOG.md; then
    echo "[version-sync] WARN — CHANGELOG.md has no entry for version $canonical"
  fi
fi

echo "[version-sync] OK — all ${#versions[@]} version fields at v${canonical}"
exit 0
