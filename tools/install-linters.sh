#!/usr/bin/env bash
# Installs the pinned infrastructure linters into ${BIN_DIR:-$HOME/.local/bin}.
# Used by `moon run root:setup` and by the CI image, so local runs and CI use the same versions.
set -euo pipefail

HADOLINT=2.15.1
KUBECONFORM=0.8.0
ACTIONLINT=1.7.12
WOODPECKER=3.15.0 # matches the homelab Woodpecker server
ORAS=1.4.0

BIN_DIR="${BIN_DIR:-$HOME/.local/bin}"
case "$(uname -m)" in
  x86_64) arch=x86_64 goarch=amd64 ;;
  aarch64 | arm64) arch=arm64 goarch=arm64 ;;
  *) echo "install-linters: unsupported architecture $(uname -m)" >&2; exit 1 ;;
esac

mkdir -p "$BIN_DIR"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

fetch() { curl -fsSL --retry 3 -o "$2" "$1"; }

# Downloads a tarball and installs the named binary from it.
from_tarball() {
  local url="$1" binary="$2"
  fetch "$url" "$tmp/archive.tar.gz"
  tar -xzf "$tmp/archive.tar.gz" -C "$tmp" "$binary"
  install -m 0755 "$tmp/$binary" "$BIN_DIR/$binary"
}

gh_release=https://github.com
fetch "$gh_release/hadolint/hadolint/releases/download/v$HADOLINT/hadolint-linux-$arch" "$tmp/hadolint"
install -m 0755 "$tmp/hadolint" "$BIN_DIR/hadolint"
from_tarball "$gh_release/yannh/kubeconform/releases/download/v$KUBECONFORM/kubeconform-linux-$goarch.tar.gz" kubeconform
from_tarball "$gh_release/rhysd/actionlint/releases/download/v$ACTIONLINT/actionlint_${ACTIONLINT}_linux_$goarch.tar.gz" actionlint
from_tarball "$gh_release/woodpecker-ci/woodpecker/releases/download/v$WOODPECKER/woodpecker-cli_linux_$goarch.tar.gz" woodpecker-cli
from_tarball "$gh_release/oras-project/oras/releases/download/v$ORAS/oras_${ORAS}_linux_$goarch.tar.gz" oras

echo "install-linters: installed hadolint, kubeconform, actionlint, woodpecker-cli and oras into $BIN_DIR"
