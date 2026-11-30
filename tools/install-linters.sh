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
  x86_64)
    arch=x86_64 goarch=amd64
    hadolint_sha=c7187db94eeeeca956519a6af171adc31453941a1e777961f6e680f697c8c507
    kubeconform_sha=9bc2bffbf71f261128533edaf912153948b7ff238f9a531ae6d34466ec287883
    actionlint_sha=8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8
    woodpecker_sha=35adf958d616588162d1329fc805f4c2f6e3ef610653175978a0180859ea0c12
    oras_sha=d8e1dce2fd8ce996f1d901845b688eb0cf505a6082897606f053825bb47935d1
    ;;
  aarch64 | arm64)
    arch=arm64 goarch=arm64
    hadolint_sha=f6198ef8090f404dbb771abfee086eb8c48ac177f30da7fd3510aca35b344b5d
    kubeconform_sha=1f53fc8e81258197a35e8603054162a5af1de8c5af13746c71ab680d9534ed87
    actionlint_sha=325e971b6ba9bfa504672e29be93c24981eeb1c07576d730e9f7c8805afff0c6
    woodpecker_sha=52d807e274fa4de3d48411371216f3074f241a5fb5a1aaddd84553bef969d5ee
    oras_sha=0791fc200831563e498638d30e8ee8aac20ad1da2610760120fe3f770e12a8a4
    ;;
  *) echo "install-linters: unsupported architecture $(uname -m)" >&2; exit 1 ;;
esac

mkdir -p "$BIN_DIR"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

fetch() {
  curl -fsSL --retry 3 -o "$2" "$1"
  printf '%s  %s\n' "$3" "$2" | sha256sum --check
}

# Downloads a tarball and installs the named binary from it.
from_tarball() {
  local url="$1" binary="$2"
  fetch "$url" "$tmp/archive.tar.gz" "$3"
  tar -xzf "$tmp/archive.tar.gz" -C "$tmp" "$binary"
  install -m 0755 "$tmp/$binary" "$BIN_DIR/$binary"
}

gh_release=https://github.com
fetch "$gh_release/hadolint/hadolint/releases/download/v$HADOLINT/hadolint-linux-$arch" "$tmp/hadolint" "$hadolint_sha"
install -m 0755 "$tmp/hadolint" "$BIN_DIR/hadolint"
from_tarball "$gh_release/yannh/kubeconform/releases/download/v$KUBECONFORM/kubeconform-linux-$goarch.tar.gz" kubeconform "$kubeconform_sha"
from_tarball "$gh_release/rhysd/actionlint/releases/download/v$ACTIONLINT/actionlint_${ACTIONLINT}_linux_$goarch.tar.gz" actionlint "$actionlint_sha"
from_tarball "$gh_release/woodpecker-ci/woodpecker/releases/download/v$WOODPECKER/woodpecker-cli_linux_$goarch.tar.gz" woodpecker-cli "$woodpecker_sha"
from_tarball "$gh_release/oras-project/oras/releases/download/v$ORAS/oras_${ORAS}_linux_$goarch.tar.gz" oras "$oras_sha"

echo "install-linters: installed hadolint, kubeconform, actionlint, woodpecker-cli and oras into $BIN_DIR"
