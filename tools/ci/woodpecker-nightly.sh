#!/usr/bin/env bash
set -euo pipefail
git config --global --add safe.directory "$CI_WORKSPACE"
export SOURCE_SHA
SOURCE_SHA=$(git rev-parse HEAD)
python3 -B tools/ci/source.py
attempt=$(( ${CI_PIPELINE_RERUNS:-0} + 1 ))
run="$CI_PIPELINE_NUMBER-$attempt"
output="target/ci/coverage-$run"

case "${1:?expected coverage or publish}" in
  coverage)
    mkdir -p target/ci
    mkdir "$output"
    exec cargo llvm-cov nextest --workspace --locked --lcov --output-path "$output/lcov.info"
    ;;
  publish) ;;
  *) exit 2 ;;
esac

export NOUMENA_REGISTRY=registry.internal.obaven.org
export DOCKER_CONFIG SSL_CERT_FILE
DOCKER_CONFIG=$(mktemp -d)
trap 'rm -rf "$DOCKER_CONFIG"' EXIT
umask 077
printf '%s\n' "${HARBOR_DOCKER_CONFIG:?}" > "$DOCKER_CONFIG/config.json"
printf '%s\n' "${HARBOR_CA_PEM:?}" > "$DOCKER_CONFIG/ca.crt"
unset HARBOR_DOCKER_CONFIG HARBOR_CA_PEM
SSL_CERT_FILE="$DOCKER_CONFIG/ca-bundle.crt"
cat /etc/ssl/certs/ca-certificates.crt "$DOCKER_CONFIG/ca.crt" > "$SSL_CERT_FILE"

oras_harbor() {
  local command=$1
  shift
  oras "$command" --registry-config "$DOCKER_CONFIG/config.json" --ca-file "$SSL_CERT_FILE" "$@"
}

test -s "$output/lcov.info"
(
  cd "$output"
  oras_harbor push --artifact-type application/vnd.noumena.coverage.v1 \
    --annotation "org.opencontainers.image.revision=${SOURCE_SHA:?}" \
    "$NOUMENA_REGISTRY/noumena/coverage:$run-coverage" lcov.info:text/plain
)
python3 -B tools/ci/storage.py --apply

results="$NOUMENA_REGISTRY/noumena/perf-results"
baseline=()
if oras_harbor pull "$results:latest" -o "$output/previous" 2>"$output/baseline-error.log"; then
  baseline=(--baseline "$output/previous/results.json")
elif ! grep -Eq '(^|[^0-9])404([^0-9]|$)|: not found$' "$output/baseline-error.log"; then
  cat "$output/baseline-error.log" >&2
  exit 1
fi
cargo run --release --locked -p noumena_perf -- run --out "$output/results.json" \
  --check docs/perf/budgets.toml --version 0.0 "${baseline[@]}"
(
  cd "$output"
  oras_harbor push --annotation "org.opencontainers.image.revision=$SOURCE_SHA" \
    "$results:latest" results.json:application/json
  oras_harbor tag "$results:latest" "nightly-$(date -u +%Y%m%d)"
)
