# 0008 — Homelab CI runs on Woodpecker; images go to the homelab registry

- **Status:** Accepted
- **Date:** 2026-11-28

## Context

The owner's Gitea has Gitea Actions turned off; the homelab already runs Woodpecker CI on Kubernetes and
a private Harbor registry. GitHub's runners can't reach the homelab over SSH, but its forge and CI are
reachable over HTTPS.

## Decision

- `.woodpecker/` holds the homelab pipelines: `ci.yaml` (`moon run :ci` on pushes to `main` and manual
  runs on `main`; pull requests and feature branches are checked on GitHub), `release.yaml`
  (release gate, then the amd64 server image to Harbor on tags), `nightly.yaml` (benchmarks on the
  reference machine, compared with the previous night's results kept in the registry) and
  `ci-image.yaml` (builds the rootless CI image).
- Pipelines run on a rootless CI image with every tool baked in, and follow the cluster's admission
  policy (`allowPrivilegeEscalation: false` on every step).
- Internal values (registry host, credentials, CA, cache) come from Woodpecker secrets, so the public
  repository carries no internal topology. The one exception is the CI image reference in `image:`
  fields, which Woodpecker can't read from a secret.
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
