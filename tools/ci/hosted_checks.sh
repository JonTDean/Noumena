#!/usr/bin/env bash
set -euo pipefail
export SOURCE_SHA
SOURCE_SHA=$(git rev-parse HEAD)
python3 -B tools/ci/source.py
if [[ "${1:?expected ci or coverage}" == ci ]] &&
   ! git show-ref --verify --quiet refs/heads/main; then
  git branch main refs/remotes/origin/main
fi

docker build --file deploy/ci-image/Containerfile --tag noumena-ci:dispatch .
docker run --rm --user 0 -e HOME=/root -e CARGO_HOME=/root/.cargo \
  -e CARGO_BUILD_JOBS=2 -e CARGO_INCREMENTAL=0 -e CARGO_PROFILE_DEV_DEBUG=0 -e CARGO_PROFILE_TEST_DEBUG=0 \
  -e MOON_NO_ACTIONS=true -e SOURCE_SHA -e GITHUB_SHA -e GITHUB_REF \
  -v "$PWD:/work" -w /work noumena-ci:dispatch bash -euc '
    git config --global --add safe.directory /work
    case "$1" in
      ci) exec moon run :ci ;;
      coverage)
        mkdir -p target/ci
        exec cargo llvm-cov nextest --workspace --locked --lcov --output-path target/ci/lcov.info
        ;;
      *) exit 2 ;;
    esac
  ' noumena-checks "$1"
