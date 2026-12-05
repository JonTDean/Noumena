# Continuous integration and releases

[Gitea](https://git.obaven.org/jdean/Noumena) is the primary private forge.
Woodpecker runs automatic checks and publishes Linux releases to Gitea, server
images to Harbor, and coverage/benchmark artifacts to Harbor. GitHub is an
explicitly requested export and hosted fallback. The homelab GitOps repository
and Flux source remain on GitHub.

## Everyday development

Use `gitea` for branches, issues and pull requests. Run `moon run :ci` locally
before pushing. Woodpecker checks branches and PRs with a full clone and an
explicit base fetch; Gitea main requires successful CI and DCO contexts for the
current revision. Every human commit needs a DCO sign-off. A dependency-bot
exception requires both the configured bot identity and the forge-verified PR
opener for the checked revision. Woodpecker's Gitea PR metadata supplies the
opener; a separate authenticated API lookup is available for other callers.

The dedicated `noumena-local` agent runs one workflow at a time on
`obaven-omega`. Default job pods have no Kubernetes API token. Only trusted
publishing steps can create disposable build pods; they cannot read cluster
Secrets or change other namespaces. Repository writers are trusted. Fork PRs
must not execute on this credentialed local system.

Every checkout uses the pinned Noumena clone plugin and a dedicated read-only
Gitea identity. The repository's HTTPS secret extension supplies
`gitea_clone_token` only for the exact image digest and the declared branch,
PR, manual, cron and tag events. Clone steps consume it through
`settings.clone_token`. Keep those steps plugin-shaped, without custom
commands, entrypoints or environment overrides.

Keep netrc forwarding disabled and verify the signed extension request and
exact image filter after changing the endpoint. Keep the clone credential
name absent from repository, organization and global fallback secrets so
clone fails closed. [Authenticated checkout evidence](design/2026-12-04-local-stack-qualification.md#rootless-ci-and-nightly)

Main images use `ci-<source SHA>` tags. Nightly coverage is stored as a Harbor
OCI artifact containing LCOV and the source revision; retrieve it with
`oras pull <reference>` using the trusted Harbor CA. Candidate tags expire
after one day and CI/coverage tags after fourteen. Release tags are retained;
physical storage reclamation depends on the configured Harbor garbage collector.
Scheduled runs use `obaven-omega`. Runs 132 and 133 established and retrieved
the benchmark baseline, verified the Harbor artifacts and qualified the
03:00 UTC daily schedule. [Nightly qualification record](design/2026-12-04-local-stack-qualification.md#rootless-ci-and-nightly)

## Local releases

Use the full workspace version for `VERSION`, including any prerelease suffix.

1. Prepare the release commit with `moon run root:release -- VERSION --no-tag`.
2. Review the release PR and merge it through protected Gitea `main`. Wait for
   the merged commit's checks to pass.
3. From a clean checkout of that exact canonical commit, run
   `cargo run --locked -p noumena_release -- tag VERSION --remote gitea`.
4. Push only the new annotated tag with `git push --no-follow-tags gitea refs/tags/vVERSION:refs/tags/vVERSION`.

The version-doc gate runs before build and publication. Keep existing release
tags fixed. [Game version procedure](versioning.md#game-version)

The local pipeline builds these archives:

- `noumena-VERSION-linux-x86_64.tar.gz`: client and server, Ubuntu 22.04 baseline.
- `noumena-VERSION-linux-aarch64-server.tar.gz`: server, glibc 2.28 baseline.

Archives include the licences and README. Shared tooling checks the tag/source,
expected archive contents, checksums and image metadata before creating the
Gitea release. It records source identity in `release-manifest.json` and publishes
`SHA256SUMS`. Failed partial uploads remain drafts; retries reject conflicting
assets. Serialize same-tag publication. For a complete draft, verify the
existing source marker and exact attachment bytes before publishing it.

Release images contain amd64 and arm64 manifests. Native amd64 verification
checks deterministic server output, HTTP health and bounded graceful shutdown
before promotion. The prerelease rehearsal records ARM64 archive and image
parity separately under isolated user-mode emulation. Stable releases update
`latest`; prereleases never do. Linux releases do not wait for Windows/macOS or
GitHub. [Local release evidence](design/2026-12-04-local-stack-qualification.md#local-release)

## Optional GitHub path

Explicitly export reviewed refs with `tools/ci/github_export.py` (see `--help`).
It defaults to dry-run, verifies selected refs against canonical Gitea, and
requires `--apply` to push. Divergent refs, moved tags, force pushes and deletions
are rejected. Keep `gh` as the explicit GitHub remote.

All GitHub workflows require manual dispatch. A normal push, PR, release tag or
schedule must start no GitHub job. Manual hosted CI validates an exported
revision. Manual hosted release builds an exact exported tag and publishes
binaries plus amd64/arm64 server images to GHCR; Windows/macOS are optional.
These jobs require no homelab network, Kubernetes credential, Harbor access, or
GitHub App. They use the same source, release gate and asset validation contracts.
Workflow dispatch definitions must exist on GitHub's default branch first.

For a reviewed main revision, export and then explicitly run hosted CI:

```sh
python3 -B tools/ci/github_export.py refs/heads/main --apply
gh workflow run ci.yml --repo JonTDean/Noumena --ref main
```

For a release, select its existing canonical tag (replace the example version):

```sh
tag=v0.1.0
python3 -B tools/ci/github_export.py "refs/tags/$tag" --apply
gh workflow run release.yml --repo JonTDean/Noumena --ref "$tag"
```

Add `-f windows=true` and/or `-f macos=true` to the release dispatch when those
clients are wanted. The default publishes the two Linux archives and the GHCR
server image. Dispatch on the release tag itself; a branch dispatch is rejected.

Hosted jobs may consume billable minutes. A billing or availability failure is
reported; it never triggers a spending-limit change or automatic provider switch.
The local workflow continues independently.

## Bootstrap and cutover

The homelab repository's `apps/vendor/ci/README.md` describes agent installation,
sealed credentials, immutable images, runtime configuration and the local
Renovate bot. Gitea publication uses a narrowly scoped credential; ordinary PR
checks need no publication or API lookup token. Keep fork approval required and
do not approve fork execution on this agent.

The local Renovate scan and scoped Harbor access are verified. Its dedicated
pull-only robot expires on **2027-03-04**. The project owner authorizes
rotation, and the homelab operator seals and verifies the replacement before
retiring the old credential. The final-main refresh and exact-head checks
follow documentation delivery. Record their results in the delivery PR
description. GitHub-only update coverage is tracked in
[B05](design/plans/ver-0.15-backlog.md#b05--unavailable-github-dependent-update-metadata).
[Renovate qualification](design/2026-12-04-local-stack-qualification.md#local-forge-and-renovate)

For mirror migration and recovery, preserve the original GitHub refs,
discussions, reviews and release assets and verify their checksums and Git
bundles. Keep author attribution and the old-to-new mapping for migrated work.
After the final-main Renovate checks pass, verify that the GitHub Renovate
App has stopped updating Noumena. Preserve the homelab repository's separate
bot. The dated qualification record tracks local protection and release
evidence. Keep pull mirroring disabled for
canonical Gitea branches containing local commits during recovery.
[Local stack qualification](design/2026-12-04-local-stack-qualification.md)

## Pulling server images

Compose and Kustomize default to
`registry.internal.obaven.org/noumena/noumena-server:latest`. Connect through the
homelab LAN/VPN, trust Harbor's CA, and use a pull-only project credential.
Compose accepts `NOUMENA_IMAGE` and `NOUMENA_VERSION`; Kustomize overlays can
replace the image repository/tag and configure a namespace-local pull Secret.
To use an explicitly published GitHub fallback, choose its GHCR reference and
matching version instead. Existing historical images remain available.
[Deployment configuration and native runtime evidence](design/2026-12-04-local-stack-qualification.md#deployment-and-runtime)

## Deferred infrastructure work

Additional build caches, dependency mirrors, optional GitHub qualification, native
Windows/macOS delivery and unavailable upstream update metadata are tracked in
[Ver. 0.15](design/plans/ver-0.15-backlog.md). That work package is documented
for later implementation and is separate from game release milestones.
