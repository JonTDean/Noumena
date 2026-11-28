#!/usr/bin/env bash
# Starts the server image detached and checks a container stop the way Kubernetes and
# `docker stop` do it: the container must be running, stop within the limit, exit 0, and
# end its log with a status line.
#
# Usage: tools/container-stop-check.sh ENGINE IMAGE [SERVER ARGS...]
set -euo pipefail

engine="$1"
image="$2"
shift 2
limit_ms=5000

cid="$("$engine" run -d "$image" "$@")"
cleanup() { "$engine" rm --force "$cid" >/dev/null 2>&1 || true; }
trap cleanup EXIT

fail() {
  echo "stop-check: $1"
  "$engine" logs "$cid" 2>&1 | tail -n 5 | sed 's/^/  log: /'
  exit 1
}

sleep 1
if [ "$("$engine" inspect --format '{{.State.Running}}' "$cid")" != "true" ]; then
  fail "the container was not running before the stop (it exited early)"
fi

start="$(date +%s%N)"
"$engine" stop --time 10 "$cid" >/dev/null || fail "the stop command failed"
end="$(date +%s%N)"
ms=$(( (end - start) / 1000000 ))

code="$("$engine" inspect --format '{{.State.ExitCode}}' "$cid")"
last="$("$engine" logs "$cid" 2>/dev/null | tail -n 1)"
[ "$ms" -lt "$limit_ms" ] || fail "the stop took ${ms} ms (limit ${limit_ms} ms)"
[ "$code" = "0" ] || fail "the container exited with code ${code}"
printf '%s\n' "$last" | grep -Eq '^tick=[0-9]+ hash=[0-9a-f]{16}$' \
  || fail "the last log line is not a status line: '${last}'"
echo "stop-check: ok (stopped in ${ms} ms; ${last})"
