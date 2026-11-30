#!/usr/bin/env bash
# The versions and checksums match the cross-build and registry tools baked into the local image.
set -euo pipefail
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
bin="${RUNNER_TEMP:?}/noumena-bin"
mkdir -p "$bin"
fetch() {
  curl -fsSL --retry 3 -o "$tmp/$2" "$1"
  printf '%s  %s\n' "$3" "$tmp/$2" | sha256sum --check
}
case "${1:?expected zig or crane}" in
  zig)
    release=zig-x86_64-linux-0.14.1
    fetch "https://ziglang.org/download/0.14.1/$release.tar.xz" "$release.tar.xz" \
      24aeeec8af16c381934a6cd7d95c807a8cb2cf7df9fa40d359aa884195c4716c
    tar -xJf "$tmp/$release.tar.xz" -C "$RUNNER_TEMP"
    ln -s "$RUNNER_TEMP/$release/zig" "$bin/zig"
    cargo install --locked cargo-zigbuild@0.24.1
    ;;
  crane)
    fetch https://github.com/google/go-containerregistry/releases/download/v0.20.3/go-containerregistry_Linux_x86_64.tar.gz \
      crane.tgz 36c67a932f489b3f2724b64af90b599a8ef2aa7b004872597373c0ad694dc059
    tar -xzf "$tmp/crane.tgz" -C "$bin" crane
    ;;
  *) exit 2 ;;
esac
printf '%s\n' "$bin" >> "${GITHUB_PATH:?}"
