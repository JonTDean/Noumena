# 0005 — GitHub is the primary forge; Gitea mirrors it

- **Status:** Superseded by the local-first decision in [ADR 0008](0008-homelab-ci-woodpecker.md)
- **Date:** 2026-11-28

## Context

The project has two remotes: GitHub and the owner's self-hosted Gitea. Contributors, issues, pull
requests and releases need one home; the homelab should still build and host images.

## Decision

GitHub is the primary home: pull requests, issues and releases happen there. Gitea mirrors GitHub, and
the homelab CI builds from the mirror and pushes server images to the owner's registry. All build logic
lives in moon tasks, so both CI systems are thin wrappers around `moon run :ci`.

## Alternatives considered

- **Gitea primary, GitHub read-only mirror** — full control on the owner's hardware, but contributors
  couldn't open pull requests where they find the project.

## Consequences

- GitHub Actions minutes are limited while the repository is private; Windows and macOS builds run only
  on `main` and nightly.
- A `ci-parity` check keeps both CI definitions calling the same task.
