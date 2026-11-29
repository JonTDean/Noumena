# Git operations

Use the sections needed for the current operation. Commands are examples: resolve branch names, remotes, paths, and scope from evidence before substituting them. Execute dependent steps sequentially and inspect each exit status.

## Inspect and choose the workspace

```sh
git rev-parse --show-toplevel
git status --short --branch
git branch -vv
git worktree list --porcelain
git remote
git log -8 --oneline
git diff --stat
git diff --cached --stat
```

Inspect remote URLs and fetch/push refspecs without leaking embedded credentials. `origin` need not be the canonical repository or writable destination. Read branch protection and the provider's default-branch metadata; do not assume `main`. In fork workflows, track canonical base and writable fork separately. Do not change tracking merely because the next push targets the fork.

If cloning is requested, verify the repository identity and destination before `git clone`. If initializing is requested, preserve existing files, check for nested repositories, choose the requested initial branch, and add only the verified remote. Do not create a hosted repository, fork, or alter visibility just to make a push succeed.

For a fresh task, fetch the intended remote and start from its verified base, not a stale local base:

```sh
git fetch upstream
git switch -c fix/123-save-settings upstream/main
```

Replace the example with actual refs. If the branch already exists, inspect and reuse it rather than resetting it with `switch -C`. A detached HEAD needs an explicit task branch before normal publication when the environment permits it; do not overwrite the environment's managed checkout rules.

For isolation, use `git worktree add -b <new-branch> <new-path> <verified-start-ref>`. Check existing registrations first. Do not check out the same branch in two worktrees or force-move a branch that another worktree has checked out. If a task depends on dirty changes, explicitly carry only its relevant changes; a new worktree will not contain them automatically.

## Pull, fetch, and integrate

`fetch` updates remote tracking information without integrating it. Prefer an explicit fetch and inspection before choosing how to integrate. On a clean checkout, an explicitly selected `git pull --ff-only <remote> <branch>` provides a fast-forward-only pull; divergence is a decision point, not permission to discard history. See the [Git pull reference](https://git-scm.com/docs/git-pull).

Compare the current branch with its remote feature branch and with the actual target base:

```sh
git fetch origin
git fetch upstream
git log --left-right --graph --oneline HEAD...origin/feat/settings
git log --left-right --graph --oneline HEAD...upstream/main
```

If tracking is `upstream/feat/settings`, inspect that ref too. If a destination branch is absent, establish that fact instead of treating a failed comparison as no differences.

- Only behind its intended upstream: fast-forward.
- Local-only/unshared commits and a linear-history policy: rebase onto the verified base.
- Published/shared commits: merge the new feature-branch history and base as needed, preserving collaborators' commits. Do not rebase published history without authorization and ownership checks.
- Dirty checkout: prefer isolated integration. If safely updating the original checkout requires temporarily saving edits, record the exact stash OID and staged/unstaged/untracked inventory; save the necessary untracked files and restore with `git stash apply --index <oid>`. Do not automatically include ignored data. Inspect restoration before dropping that exact stash. On conflicts, retain the stash and explain the recovery state. Never blindly `stash pop` or erase unrelated work.

Resolve conflicts by reading both changes and their callers/tests. Never blanket-select `ours` or `theirs`. Run relevant checks on the resulting tree. Continue only the operation you own; use its matching `--abort` if safe recovery is needed. Do not use `reset --hard` or `clean -fd` to make synchronization succeed.

## Commit a reviewable slice

Inspect existing staged changes before staging. Use explicit paths or `git add -p`; avoid `git add .`, `git add -A`, and `git commit -a` when unrelated work could be included. If somebody else's changes are already staged, preserve their index and use isolation or carefully scoped commits rather than silently including or unstaging them.

```sh
git diff --cached --check
git diff --cached
git status --short
```

Run the size checker and relevant repository checks before committing. A staged subset is not validated merely because the larger working tree passed tests: validate the exact proposed snapshot in isolation when unstaged changes could affect the result. For ordinary docs/config changes, use the meaningful validator rather than adding artificial tests.

Check for credentials, local `.env` files, private logs, build output, unintended binaries, and generated churn. Respect `.gitignore`, `.gitattributes`, LFS, submodule pointer changes, hooks, and signing rules. Do not bypass hooks or change global Git identity/configuration to fix a failure.

Use the repository's message convention; otherwise use a concise imperative subject, roughly 72 characters or less, and a body explaining non-obvious intent. Include issue references where appropriate. Conventional Commits are a fallback only if suitable for the repository. Keep behavior and its tests together; every commit should leave a coherent state.

Amend or squash local-only task commits when useful. Published changes generally receive follow-up commits. Measure each proposed commit and the whole PR; commit count does not replace the line/file limits.

## Push and retry

Inspect outgoing commits and verify the target repository and branch immediately before pushing. For an existing branch, use an explicit destination:

```sh
git push origin HEAD:refs/heads/feat/settings
```

Use `--set-upstream` for a new branch only when that is the intended tracking relationship. Do not push all branches/tags or use `--mirror`. Direct pushes to a protected/default branch require applicable authorization and repository policy.

After success, verify the destination SHA with provider metadata or `git ls-remote <remote> refs/heads/<branch>` and compare it with the intended local commit. Never interpret a timeout or transport failure as proof that nothing changed.

A non-fast-forward rejection requires fetching the actual push destination, inspecting its new commits, integrating them, and rerunning affected verification. Make at most two reconciliation attempts for a repeatedly moving branch, then report the concurrency blocker and retain the prepared work. For authentication/policy failures, diagnose once and stop blind retries.

For an already authorized rewrite of an owned, unshared feature branch, capture and inspect the destination's full SHA **before** rewriting. Preserve a recovery ref. Push only that branch with an explicit lease:

```sh
git push --force-with-lease=refs/heads/feat/settings:EXPECTED_SHA origin HEAD:refs/heads/feat/settings
```

Replace `EXPECTED_SHA` with the reviewed old tip. A lease failure means stop and inspect the newly published work; do not just substitute its new SHA and retry. A lease checks concurrent movement, not permission to discard history. Avoid bare `--force` and implicit leases affected by background fetches. See the [Git push reference](https://git-scm.com/docs/git-push).

## Recovery and cleanup

Use `git reflog`, logs, and a recovery branch to preserve recoverable commits before destructive repair. For changes already shared or merged, normally create a tested `git revert` commit and publish through the usual review path. Reverting a merge requires identifying its correct mainline; do not guess. Use `cherry-pick` for scoped authorized backports and link provenance. Diagnose with `bisect` in an isolated checkout if needed.

Delete only task branches/worktrees whose work is confirmed integrated and no longer needed. Check dirty files, untracked artifacts, locks, and other users/processes first. A squash/rebase merge may leave the old feature tip outside the base's ancestry: verify hosted merge evidence and the integrated change before considering deletion; a failed `git branch -d` is not justification for `-D`. Retain recovery refs while their data may still be needed. Do not blindly prune missing registrations.

Remote deletion is a separate mutation: use it only within the requested cleanup scope and after verifying the branch has not gained new work. Use a lease against the reviewed remote tip for deletion where supported. Do not delete the default branch or unrelated branches. An authorized local sync after merge still needs to preserve dirty work.
