---
name: git-workflow
description: Use when work involves Git branches, commits, pulling or pushing, issues, pull requests or merge requests, CI, review, merging, releases, or recovery, especially when changes must stay small and reviewable.
---

# Git workflow

Carry the requested work through its authorized Git lifecycle. Keep each change reviewable, preserve existing work, and verify remote results.

## Scope and authorization

Follow the user's current and earlier instructions, then repository instructions and contribution rules, then these defaults. Reuse existing authorization; do not ask again for steps already requested or clearly necessary to deliver the requested result.

- A request to open a PR includes the necessary task commits and branch push to the intended repository. It does not authorize merging, deployment, or a release.
- A request to merge when ready authorizes merging after the checks below pass. A request for local edits or a review does not imply publishing issues, comments, or branches.
- Creating this skill is not authorization to execute its publishing workflow. Use only the facilities relevant to the actual task; a small fix need not gain an issue or project ceremony.
- Finish authorized preparation before asking about a genuinely missing permission. Report the exact blocked action and source of the restriction. Never expose credentials to resolve access problems.

## Start with current evidence

Inspect applicable `AGENTS.md`, contribution guides, templates, branch/commit conventions, hooks, and CI definitions. Record current branch/HEAD, dirty index and worktree, linked worktrees, in-progress Git operations, tracking configuration, intended fetch/push remotes, hosting provider, and actual target branch. Sanitize credentials in remote URLs before displaying them.

Read [Git operations](references/git-operations.md) before branching, syncing, committing, pushing, or recovering history. Read [issues and PRs](references/issues-and-prs.md) for hosted actions, CI, review, merge, and release handling. Prefer a capable connected provider tool; use the installed provider CLI or documented API for gaps.

Keep unrelated staged, unstaged, and untracked work intact. Use isolation when the current checkout cannot safely host the task. An existing merge/rebase/cherry-pick belongs to its initiator; inspect before continuing or aborting it.

## Size policy

These are configurable workflow defaults, not Git or hosting-service limits. Repository policy or an explicit user choice takes precedence.

| Unit | Target changed lines | Target files | Split above changed lines | Split above files |
| --- | ---: | ---: | ---: | ---: |
| Commit | 200 | 10 | 400 | 15 |
| PR / MR | 400 | 20 | 800 | 30 |

Changed lines means additions **plus** deletions. Count handwritten code, tests, configuration, and documentation. Measure the staged snapshot for a commit and the full merge-base diff against the intended PR base for a PR. Many small commits do not make one oversized PR small. Count every changed file by default.

Run the bundled read-only checker from the repository; replace `SKILL_DIR` with this skill's absolute directory:

```sh
python3 SKILL_DIR/scripts/measure_diff.py --staged
python3 SKILL_DIR/scripts/measure_diff.py --base origin/main
```

Substitute the verified fetched base for `origin/main`. The helper requires Python 3 and Git. It emits JSON with raw totals, review totals, per-file counts, limits, and status. It fetches nothing and changes nothing. PR mode counts committed changes only; inspect dirty/untracked files separately. Renames are conservatively counted as deletion plus addition.

- Exit 0: within ceilings; `above-target` still calls for a split assessment. Exit 1: measurement error, not a pass. Exit 2: split required. Exit 3: binary content needs manual size/content review; line count is unknown. Exit 2 can also contain binaries.
- Generated output, vendored imports, lockfiles, and pure moves may be reported separately **after inspecting and justifying each path**. Repeat `--mechanical EXACT_PATH` using repository-relative paths. No automatic exclusions; raw totals remain visible. Binary files always require manual review. A dependency upgrade's semantic impact still needs review.
- Use `--max-lines` / `--max-files` only to reflect an actual repository or user policy, not to make a failing measurement pass.
- Above either split ceiling, split by independently understandable behavior. Keep implementation and its tests together. Separate unrelated refactors, formatting, dependencies, and features; each resulting commit/PR must remain coherent and verifiable.
- If an atomic change cannot be split without breaking correctness, document an exception in the commit/PR: measured raw/review size, exact excluded paths and reasons, why splitting is unsafe, and review/test guidance. Do not manufacture broken intermediate states to meet a number. Repository approval requirements still apply.

## Delivery sequence

1. Reuse a relevant issue and existing branch/PR when present. Create missing tracking only when in scope; define observable acceptance criteria.
2. Fetch the correct base and create or continue a short-lived task branch. Name new branches `feat/`, `fix/`, `docs/`, `refactor/`, `test/`, or `chore/` plus a short slug, optionally an existing issue number. Respect repository conventions.
3. Implement and validate a coherent slice. Review staged content, measure it, and commit only the intended paths/hunks. Check hooks and signing requirements.
4. Inspect the complete PR diff and size, sync safely if necessary, then push the explicit intended branch. Reconcile remote state after an ambiguous response before retrying.
5. Create or update the PR with correct head/base, current scope, actual test evidence, issue links, and any size exception. Use draft status for unfinished work or unmet readiness requirements.
6. Address review, verify CI for the current head or its verified merge candidate, and merge only within the authorized scope and repository policy. Verify completion remotely, then close satisfied issues and clean up eligible task branches/worktrees.

## Noumena CI policy

For this repository, run Linux CI, coverage, image builds and Linux release work on the homelab. Windows/macOS jobs run only for releases or explicit manual requests. New server images are published to Harbor; GitHub remains the source, PR-check and binary-release host. See [the CI guide](../../../docs/ci.md) for runner and bootstrap requirements.

When a job is blocked by billing or runner availability, inspect its annotations and actual runner assignment. Do not repeatedly rerun it, raise a spending limit, substitute a paid runner, or bypass required checks. Preserve the `ci` and `dco` check identities. A workflow migration needs a fresh run containing the new workflow; rerunning an old run does not change its configuration.

Batch coherent work and validate locally before pushing, while retaining the commit/PR size policy above. Report queued, infrastructure-blocked and code-failing checks separately. Claim success only for the relevant revision after the actual jobs finish; running runner/controller pods are not CI success.

## Completion evidence

Report the branch and commit, issue/PR URLs when applicable, validation actually completed, size exceptions, and the confirmed remote state. Distinguish local commit, successful push, open PR, queued merge, completed merge, and deployment. Name outstanding blockers precisely.

Watch for these common failures: stale CI from an older head, two-dot PR diffs, automatic duplicate creation after timeouts, blanket staging in a dirty checkout, treating a rejected push as permission to force, and assuming a squash merge makes the feature tip an ancestor of the base.
