#!/usr/bin/env bash
set -euo pipefail
# Extend system trust without root or disabling certificate verification.
mkdir -p "$HOME/.ssl"
cat /etc/ssl/certs/ca-certificates.crt /etc/noumena/harbor/ca.crt > "$HOME/.ssl/ca-bundle.crt"
export SSL_CERT_FILE="$HOME/.ssl/ca-bundle.crt"
export CARGO_HTTP_CAINFO="$SSL_CERT_FILE"
export NODE_EXTRA_CA_CERTS=/etc/noumena/harbor/ca.crt
export DOCKER_CONFIG=/etc/noumena/harbor
exec /home/runner/run.sh
