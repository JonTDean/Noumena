#!/usr/bin/env bash
set -euo pipefail
git config --global --add safe.directory "$CI_WORKSPACE"
export SOURCE_SHA
SOURCE_SHA=$(git rev-parse HEAD)
python3 -B tools/ci/source.py
export NOUMENA_CI_RUN_ID
attempt=$(( ${CI_PIPELINE_RERUNS:-0} + 1 ))
run="$CI_PIPELINE_NUMBER-$attempt"

kube() {
  python3 -B tools/ci/runtime.py -- python3 -B tools/ci/kube.py "$@"
}

release_source() {
  tag="${CI_COMMIT_TAG:?}"
  python3 -B tools/ci/source.py --tag "$tag"
  image=target/ci/image.json
  dist=target/ci/dist
  notes=target/ci/notes.md
}

warm_rust_toolchain() {
  # Warm rust-toolchain.toml serially before Moon fans out parallel Cargo tasks,
  # avoiding concurrent rustup races or read-only /usr/local/rustup failures when
  # a PR updates targets/components ahead of the pinned CI image digest.
  if ! rustc --version; then
    export RUSTUP_HOME="${HOME:-/tmp}/.rustup"
    mkdir -p "$RUSTUP_HOME"
    rustc --version
    rustup default "$(rustup show active-toolchain | cut -d' ' -f1)"
  fi
}

case "${1:?workflow action required}" in
  ci)
    git branch --force main refs/remotes/origin/main
    warm_rust_toolchain
    # Match hosted_checks.sh memory/linker bounds and serialize Moon tasks inside the
    # 12Gi CI pod so Cargo tasks reuse target artifacts without lock or RAM thrashing.
    export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
    export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
    export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"
    export MOON_CONCURRENCY="${MOON_CONCURRENCY:-1}"
    export NEXTEST_TEST_THREADS="${NEXTEST_TEST_THREADS:-2}"
    export CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}"
    exec moon run :ci
    ;;
  dco)
    branch=main
    PR_FORGE= PR_AUTHOR=
    if [[ "$CI_PIPELINE_EVENT" == pull_request ]]; then
      branch="${CI_COMMIT_TARGET_BRANCH:?}"
      forge_url="${CI_FORGE_URL:-}"
      if [[ "${CI_FORGE_TYPE:-}" == gitea && "${forge_url%/}" == https://git.obaven.org &&
            "${CI_REPO:-}" == jdean/Noumena ]]; then
        PR_FORGE=gitea PR_AUTHOR="${CI_PIPELINE_AUTHOR:-}"
      fi
    fi
    export PR_FORGE PR_AUTHOR
    exec tools/dco-check.sh "refs/remotes/origin/$branch" "$SOURCE_SHA"
    ;;
  main-image)
    export NOUMENA_CI_RUN_ID="$run-main-image"
    kube image --tag "ci-$SOURCE_SHA" --platforms linux/amd64
    ;;
  release-gate)
    release_source
    cargo run -q --locked -p noumena_release -- gate "${tag#v}"
    mkdir -p target/ci
    mkdir "$dist"
    git cliff --current --use-branch-tags --strip header > "$notes"
    ;;
  release-build)
    release_source
    for platform in linux-x86_64 linux-aarch64-server; do
      case "$platform" in
        linux-x86_64) target=x86_64-unknown-linux-gnu ;;
        linux-aarch64-server) target=aarch64-unknown-linux-gnu ;;
      esac
      binaries=$(mktemp -d "target/ci/$platform.XXXXXX")
      # Archive platform names can contain underscores, unlike workload run labels.
      export NOUMENA_CI_RUN_ID="$run-${platform//_/-}"
      kube release-build --target "$target" --out "$binaries"
      python3 -B tools/ci/release_assets.py pack --tag "$tag" --platform "$platform" \
        --binaries "$binaries" --dist "$dist"
    done
    ;;
  release-image)
    release_source
    test ! -e "$image"
    export NOUMENA_CI_RUN_ID="$run-release-image"
    args=(image --tag "${tag#v}" --release-tag "$tag" --platforms linux/amd64,linux/arm64)
    case "${tag%%+*}" in *-*) ;; *) args+=(--publish-latest) ;; esac
    kube "${args[@]}"
    ;;
  release-publish)
    release_source
    python3 -B tools/ci/release_assets.py manifest --tag "$tag" --dist "$dist" --image "$image"
    exec python3 -B tools/ci/gitea_release.py --tag "$tag" --dist "$dist" --image "$image" --notes "$notes"
    ;;
  *)
    printf 'Unknown Woodpecker workflow action: %s\n' "$1" >&2
    exit 2
    ;;
esac
