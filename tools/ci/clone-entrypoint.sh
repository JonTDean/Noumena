#!/bin/sh
# Woodpecker passes the repository credential as an image-filtered plugin setting.
set +x
set -eu

fail() {
    echo "noumena-clone: $1" >&2
    exit 2
}

origin=https://git.obaven.org/jdean/Noumena.git
[ "${CI_REPO_CLONE_URL:-}" = "$origin" ] || fail "expected Noumena HTTPS clone URL"
[ "$#" -eq 0 ] || fail "expected Woodpecker plugin settings"

# The compiler's image filter does not restrict which setting receives a secret.
# Inspect names only so diagnostics cannot expose an incorrectly mapped value.
awk 'BEGIN {
    for (key in ENVIRON)
        if (key ~ /^PLUGIN_/ &&
            key !~ /^PLUGIN_(CLONE_TOKEN|DEPTH|FETCH_TARGET_BRANCH|HOME|PARTIAL|REF|TAGS)$/)
            exit 1
}' || fail "unexpected clone setting"
[ "${PLUGIN_HOME:-/tmp}" = /tmp ] || fail "clone home must be /tmp"
[ "${PLUGIN_DEPTH:-0}" = 0 ] &&
    [ "${PLUGIN_PARTIAL:-false}" = false ] &&
    [ "${PLUGIN_FETCH_TARGET_BRANCH:-true}" = true ] &&
    [ "${PLUGIN_TAGS:-true}" = true ] ||
    fail "invalid clone setting"

case "${CI_PIPELINE_EVENT:-}:${PLUGIN_REF:-}" in
    push:|pull_request:|manual:|cron:|push:refs/heads/main|pull_request:refs/heads/main|manual:refs/heads/main)
        ;;
    tag:refs/tags/v[0-9]*)
        [ "$PLUGIN_REF" = "${CI_COMMIT_REF:-}" ] &&
            git check-ref-format "$PLUGIN_REF" >/dev/null 2>&1 || fail "invalid clone setting"
        ;;
    *) fail "invalid clone setting for pipeline event" ;;
esac

case "${PLUGIN_CLONE_TOKEN:-}" in
    ''|*[!a-zA-Z0-9._-]*) fail "missing or invalid clone token" ;;
esac

# Use compiler metadata for the event checkout, never a plugin setting.
sha=${CI_COMMIT_SHA:-}
case "$sha" in
    ''|*[!0-9a-f]*) fail "invalid event commit" ;;
esac
[ "${#sha}" -eq 40 ] || [ "${#sha}" -eq 64 ] || fail "invalid event commit"
workspace=${CI_WORKSPACE:-}
case "$workspace" in
    /*) [ ! -L "$workspace" ] || fail "unexpected clone workspace" ;;
    *) fail "unexpected clone workspace" ;;
esac

# Read only the config produced by a previous clone container. System/global
# settings, includes, worktrees, hooks and redirects cannot change the fetch.
unset GIT_DIR GIT_COMMON_DIR GIT_WORK_TREE GIT_CONFIG GIT_CONFIG_PARAMETERS
export HOME=/tmp GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/tmp/noumena-clone.gitconfig
export GIT_CONFIG_COUNT=2
export GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=/dev/null
export GIT_CONFIG_KEY_1=http.followRedirects GIT_CONFIG_VALUE_1=false
gitdir=$workspace/.git
if [ -e "$gitdir" ] || [ -L "$gitdir" ]; then
    [ -d "$gitdir" ] && [ ! -L "$gitdir" ] &&
        [ ! -e "$gitdir/commondir" ] && [ ! -L "$gitdir/commondir" ] &&
        [ -f "$gitdir/config" ] && [ ! -L "$gitdir/config" ] ||
        fail "unexpected Git configuration"
    keys=$(git config --file "$gitdir/config" --no-includes --list --name-only 2>/dev/null) ||
        fail "unexpected Git configuration"
    printf '%s\n' "$keys" | awk '
        !/^(core\.(repositoryformatversion|filemode|bare|logallrefupdates)|extensions\.objectformat|remote\.origin\.(url|fetch))$/ {
            exit 1
        }
    ' || fail "unexpected Git configuration"
    existing=$(git -C "$workspace" remote get-url --all origin 2>/dev/null) ||
        fail "expected canonical origin in the reused checkout"
    [ "$existing" = "$origin" ] || fail "expected canonical origin in the reused checkout"
fi

# Keep the netrc in the clone container and scope network access to Git fetches.
export PLUGIN_HOME=/tmp PLUGIN_DEPTH=0 PLUGIN_PARTIAL=false PLUGIN_RECURSIVE=false PLUGIN_LFS=false
export CI_NETRC_MACHINE=git.obaven.org CI_NETRC_USERNAME=noumena-clone
export CI_NETRC_PASSWORD="$PLUGIN_CLONE_TOKEN"
unset PLUGIN_CLONE_TOKEN
exec /bin/plugin-git
