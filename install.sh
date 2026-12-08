#!/usr/bin/env bash
# 404 installer for Linux (x86_64).
# Downloads the AppImage from GitHub Releases, verifies its SHA-256 and installs it to ~/.local/bin/404.
#   curl -fsSL https://raw.githubusercontent.com/404chat/404/main/install.sh | bash
set -euo pipefail

repo="404chat/404"
if [ -n "${N404_VERSION:-}" ]; then
  base="https://github.com/${repo}/releases/download/v${N404_VERSION}"
else
  base="https://github.com/${repo}/releases/latest/download"
fi

case "$(uname -m)" in
  x86_64|amd64) ;;
  *) echo "Unsupported architecture: $(uname -m)" >&2; exit 1 ;;
esac

name="404-linux-x86_64.AppImage"
dest="${HOME}/.local/bin"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

echo "> Downloading 404..."
curl -fL --proto '=https' --tlsv1.2 "${base}/${name}" -o "${tmp}/${name}"
curl -fsSL --proto '=https' --tlsv1.2 "${base}/SHA256SUMS" -o "${tmp}/SHA256SUMS"

expected="$(grep " ${name}\$" "${tmp}/SHA256SUMS" | cut -d' ' -f1)"
actual="$(sha256sum "${tmp}/${name}" | cut -d' ' -f1)"
if [ -z "$expected" ] || [ "$expected" != "$actual" ]; then
  echo "Checksum mismatch. Download discarded." >&2
  exit 1
fi

mkdir -p "$dest"
install -m 755 "${tmp}/${name}" "${dest}/404"
echo "> Installed to ${dest}/404"
case ":${PATH}:" in *":${dest}:"*) ;; *) echo "  Add ${dest} to your PATH to run it as: 404" ;; esac
