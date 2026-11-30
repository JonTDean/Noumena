#!/usr/bin/env bash
# Checks each commit in BASE..HEAD for a DCO Signed-off-by line.
# CI supplies PR_AUTHOR from the authenticated forge identity for this PR.
# Only that forge's configured bot can exempt commits with its exact author email.
# Usage: PR_FORGE=github|gitea PR_AUTHOR=<verified-login> tools/dco-check.sh BASE HEAD
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo 'usage: tools/dco-check.sh BASE HEAD' >&2
  exit 2
fi

base=$(git --no-replace-objects rev-parse --verify --end-of-options "${1}^{commit}")
head=$(git --no-replace-objects rev-parse --verify --end-of-options "${2}^{commit}")
commits=$(git --no-replace-objects rev-list "$base..$head")

bot_login=""
bot_email=""
case "${PR_FORGE:-}" in
  github)
    bot_login="renovate[bot]"
    bot_email="29139614+renovate[bot]@users.noreply.github.com"
    ;;
  gitea)
    bot_login="${GITEA_BOT_LOGIN:-}"
    bot_email="${GITEA_BOT_EMAIL:-}"
    ;;
esac

missing=""
for sha in $commits; do
  if [ -n "$bot_login" ] && [ -n "$bot_email" ] && [ "${PR_AUTHOR:-}" = "$bot_login" ]; then
    author=$(git --no-replace-objects log -1 --format=%ae "$sha")
    if [ "$author" = "$bot_email" ]; then
      continue
    fi
  fi
  message=$(git --no-replace-objects log -1 --format=%B "$sha")
  if ! grep -q '^Signed-off-by: ' <<< "$message"; then
    missing="$missing $sha"
  fi
done

if [ -n "$missing" ]; then
  echo "::error::Commits without a Signed-off-by line (use git commit -s):$missing"
  exit 1
fi
echo "dco: every commit is signed off"
