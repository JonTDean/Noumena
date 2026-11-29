#!/usr/bin/env bash
# Checks that every commit in BASE..HEAD carries a DCO Signed-off-by line.
#
# One exemption: Renovate's dependency updates. A sign-off certifies a person's authorship, so a
# bot can't give one. A commit is exempt only when the pull request was opened by the Renovate app
# (PR_AUTHOR, set from the GitHub event; contributors can't fake it) AND the commit's author is the
# Renovate bot. A contributor who sets their author email to the bot's is still checked.
#
# Usage: PR_AUTHOR=<login> tools/dco-check.sh BASE HEAD
set -euo pipefail

base="$1"
head="$2"
bot_login="renovate[bot]"
bot_email="29139614+renovate[bot]@users.noreply.github.com"

missing=""
for sha in $(git rev-list "$base..$head"); do
  if [ "${PR_AUTHOR:-}" = "$bot_login" ] && [ "$(git log -1 --format=%ae "$sha")" = "$bot_email" ]; then
    continue
  fi
  if ! git log -1 --format=%B "$sha" | grep -q '^Signed-off-by: '; then
    missing="$missing $sha"
  fi
done

if [ -n "$missing" ]; then
  echo "::error::Commits without a Signed-off-by line (use git commit -s):$missing"
  exit 1
fi
echo "dco: every commit is signed off"
