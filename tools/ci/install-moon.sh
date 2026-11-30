#!/usr/bin/env bash
# Install the verified Linux x86_64 binaries for the CI base image.
set -euo pipefail
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
bin="${BIN_DIR:?}"

install_tool() {
  local name="$1" version="$2" sha="$3"
  local release="${name}_cli-x86_64-unknown-linux-gnu"
  curl -fsSL --retry 3 -o "$tmp/$release.tar.xz" \
    "https://github.com/moonrepo/$name/releases/download/v$version/$release.tar.xz"
  printf '%s  %s\n' "$sha" "$tmp/$release.tar.xz" | sha256sum --check
  tar -xJf "$tmp/$release.tar.xz" -C "$tmp" "$release/$name"
  install -m 0755 "$tmp/$release/$name" "$bin/$name"
}

install_tool moon 2.6.0 a4e11c474f0d9c10350a95fcf4f0d8dd6ee52fc332d551ee33701bb1c9ea70d2
install_tool proto 0.58.0 7464962d4601e9ff663124f71cc2d48baf7aa3ac70c84a073805585279ae709b
