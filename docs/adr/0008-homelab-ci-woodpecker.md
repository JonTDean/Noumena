# 0008 — Linux CI runs in the homelab and publishes images to Harbor

- **Status:** Accepted
- **Date:** 2026-11-28
- **Updated:** 2026-11-29

## Context

The owner's Gitea has Gitea Actions turned off; the homelab already runs Woodpecker CI on Kubernetes and
a private Harbor registry. GitHub remains the primary forge and binary release host. A
repository-scoped ARC pool can run GitHub's Linux checks in the homelab alongside Woodpecker.

## Decision

- GitHub routes Linux CI, DCO, coverage, image and release jobs to the ephemeral
  `noumena-linux` pool, with one runner at a time. Windows and macOS builds run on release tags
  and by manual dispatch.
- GitHub's Linux jobs build and smoke-test server images on Kubernetes. GitHub release workflows
  own Harbor release tags for amd64 and arm64 and update `latest` on stable releases. GitHub
  continues to publish the binary archives. Existing GHCR images are preserved.
- Woodpecker runs `moon run :ci` on mirrored main pushes and manual main runs, builds the shared
  rootless CI image, and benchmarks on the reference machine. Its pipeline steps follow the
  cluster's admission policy and use secrets for registry authentication and CA trust.
- The runner is scoped to the private repository and its trusted writers. Disable private-fork
  workflows before activation. See [Continuous integration](../ci.md) for setup requirements,
  coverage artifacts and image consumers.
- Shell variables in pipeline files are written `$$VAR`, because Woodpecker substitutes `$VAR` itself;
  `moon run root:lint-infra` checks this.
- Gitea gets commits as a pull mirror of GitHub, syncing every 10 minutes. Mirror syncs do fire the push
  webhooks Woodpecker listens to (verified 2026-11-28, below), so no fallback is needed.
- Every pipeline declares its own clone step; Woodpecker's default clone is rejected by the admission
  policy. `lint-infra` checks this.

## Alternatives considered

- **Turn on Gitea Actions** — reuses GitHub's workflow format, but duplicates CI infrastructure the
  homelab already runs.
- **Run all CI on GitHub** — simpler, but loses the reference machine for benchmarks and the homelab
  image registry.

## Consequences

- Two CI systems, kept equivalent by the `ci-parity` check and by keeping logic in moon tasks.
- **Verified 2026-11-28:** commits merged on GitHub reached Gitea through mirror syncs and started
  Woodpecker `push` pipelines by themselves, and `ci` passed on `main` (`8a12510`, Woodpecker pipeline 6).
- Woodpecker's `ci` only runs on `main`. On other refs (feature branches, and the `refs/pull/*` refs the
  mirror copies from GitHub) moon compares against `main`, which the clone doesn't contain.
- The homelab Harbor's database must be healthy for image pushes: a push failed with HTTP 500 while its
  Postgres was in recovery mode (2026-11-28 21:35 UTC).
