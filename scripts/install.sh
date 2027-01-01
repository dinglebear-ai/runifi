#!/usr/bin/env bash
set -euo pipefail

REPO="${UNIFI_RMCP_REPO:-dinglebear-ai/runifi}"
INSTALL_DIR="${INSTALL_DIR:-${HOME}/.local/bin}"
VERSION="${UNIFI_RMCP_VERSION:-latest}"
RELEASE_BASE_URL="${UNIFI_RMCP_RELEASE_BASE_URL:-}"
BINARY_NAME="runifi"

usage() {
  cat <<'USAGE'
Install runifi from GitHub Releases.

Environment:
  INSTALL_DIR      Destination directory (default: ~/.local/bin)
  UNIFI_RMCP_VERSION Release tag such as v0.2.0 (default: latest)
  UNIFI_RMCP_REPO    GitHub repo owner/name (default: dinglebear-ai/runifi)
USAGE
}

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
  usage
  exit 0
fi

need() {
  command -v "$1" >/dev/null 2>&1 || {
    printf 'error: %s is required
' "$1" >&2
    exit 1
  }
}

target_asset() {
  local os arch
  os="$(uname -s | tr '[:upper:]' '[:lower:]')"
  arch="$(uname -m)"

  case "${os}:${arch}" in
    darwin:arm64)
      printf '%s-macos-arm64.tar.gz' "${BINARY_NAME}"
      ;;
    linux:x86_64|linux:amd64)
      printf '%s-x86_64.tar.gz' "${BINARY_NAME}"
      ;;
    mingw*:x86_64|msys*:x86_64|cygwin*:x86_64)
      printf '%s-windows-x86_64.tar.gz' "${BINARY_NAME}"
      ;;
    *)
      printf 'error: unsupported platform %s/%s
' "${os}" "${arch}" >&2
      exit 1
      ;;
  esac
}

need curl
need install
need mktemp
need tar

asset="$(target_asset)"
tmpdir="$(mktemp -d)"
trap 'rm -rf "${tmpdir}"' EXIT

if [[ -n "${RELEASE_BASE_URL}" ]]; then
  url="${RELEASE_BASE_URL%/}/${VERSION}/${asset}"
elif [[ "${VERSION}" == "latest" ]]; then
  url="https://github.com/${REPO}/releases/latest/download/${asset}"
else
  url="https://github.com/${REPO}/releases/download/${VERSION}/${asset}"
fi

mkdir -p "${INSTALL_DIR}"
if [[ ! -w "${INSTALL_DIR}" ]]; then
  printf 'error: install dir is not writable: %s
' "${INSTALL_DIR}" >&2
  exit 1
fi

printf 'Downloading %s
' "${url}" >&2
curl -fsSL "${url}" -o "${tmpdir}/${asset}"
curl -fsSL "${url}.sha256" -o "${tmpdir}/checksum"
expected="$(awk 'NR==1 {print $1}' "${tmpdir}/checksum")"
[[ "$expected" =~ ^[a-fA-F0-9]{64}$ ]] || { echo 'Invalid checksum' >&2; exit 1; }
if command -v sha256sum >/dev/null; then
  actual="$(sha256sum "${tmpdir}/${asset}" | awk '{print $1}')"
else
  actual="$(shasum -a 256 "${tmpdir}/${asset}" | awk '{print $1}')"
fi
[[ "$actual" == "$expected" ]] || { echo 'Checksum mismatch' >&2; exit 1; }
member="$BINARY_NAME"
if [[ "$asset" == *windows* ]]; then member="$member.exe"; fi
[[ "$(tar -tzf "${tmpdir}/${asset}")" == "$member" ]] || exit 1
[[ "$(tar -tvzf "${tmpdir}/${asset}")" == -* ]] || exit 1
tar -xzf "${tmpdir}/${asset}" -C "${tmpdir}"

binary="${tmpdir}/${BINARY_NAME}"
if [[ ! -f "${binary}" && -f "${tmpdir}/${BINARY_NAME}.exe" ]]; then
  binary="${tmpdir}/${BINARY_NAME}.exe"
fi
if [[ ! -f "${binary}" ]]; then
  printf 'error: archive did not contain %s binary
' "${BINARY_NAME}" >&2
  exit 1
fi

install -m 755 "${binary}" "${INSTALL_DIR}/${BINARY_NAME}"
printf 'Installed %s to %s/%s
' "${BINARY_NAME}" "${INSTALL_DIR}" "${BINARY_NAME}"
printf 'Run: %s --version
' "${BINARY_NAME}"
