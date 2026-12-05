# 0008 — Local development and delivery, optional GitHub export

- **Status:** Accepted. [Local stack qualification](../design/2026-12-04-local-stack-qualification.md) records each live gate.
- **Date:** 2026-11-28
- **Updated:** 2026-12-05
- **Supersedes:** [ADR 0005](0005-forge-github-primary.md)

## Context

GitHub billing has blocked hosted checks. The homelab already runs Gitea,
Woodpecker and Harbor. Running GitHub's scheduler against local ARC workers
would still require GitHub credentials and availability for normal work.

## Decision

Gitea is Noumena's primary private forge. Woodpecker runs automatic CI/DCO for
branches and pull requests, plus main image builds, scheduled coverage/benchmarks,
and Linux release publication. Gitea hosts release downloads and Harbor hosts
images and coverage. Local Linux releases include the x86_64 client/server and
ARM64 server; they do not wait for Windows or macOS.

A dedicated repository-labelled Woodpecker agent runs one workflow at a time on
`obaven-omega`. Separate pipeline and build namespaces, scoped API access,
resource limits, admission/network controls and orphan cleanup bound execution.
Repository writers are trusted; untrusted forks do not run with local privileges.

GitHub remains an optional export destination. All GitHub workflows require
manual dispatch; they use hosted runners and can publish binaries and GHCR
images without homelab access. Native Windows/macOS builds are optional. There
is no automatic fallback, spending-limit change, or GitHub App/ARC requirement.
Explicit exports verify canonical Gitea refs and reject divergence; they never
force-push or prune GitHub. Versioned releases and source provenance are retained.

## Migration and consequences

Back up Git refs, historical discussions and release assets before converting
the existing mirror. Move active human work with attribution and identifier
mapping, and recreate dependency updates through local Renovate. Keep historical
GitHub records. The local qualification record links verified protected
Gitea merges, authenticated CI checkout, nightly schedule qualification,
the initial Renovate scan, and the published prerelease. The final-main
Renovate refresh follows delivery of the qualification record. Keep pull
mirroring disabled for canonical Gitea branches with local commits.
[Qualification status](../design/2026-12-04-local-stack-qualification.md)

The homelab GitOps repository and Flux source remain on GitHub. Local execution
is not an airgap: dependency downloads may still use external hosts. GitHub's
manual fallback can incur charges and may remain unavailable while billing is
blocked, without preventing local delivery.

Both wrappers invoke shared Moon, source-verification, packaging and release
validation code. Workflow parity checks enforce local defaults and manual-only
GitHub triggers. Existing historical GHCR images and release assets are preserved.
