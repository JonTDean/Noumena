# Noumena local stack qualification

Evidence checkpoint **2026-12-05, 01:55 UTC**. Ver. 0.9–0.14 identifies
infrastructure work on the local development and release path. The
[approved execution plan](plans/2026-12-04-local-workflow.md) retains the
existing game milestones.

| Task | Status at this checkpoint | Evidence |
| --- | --- | --- |
| 9 · Deployment and runtime | Native main image and deployment configuration verified | [Main run 126](https://ci.obaven.org/repos/6/pipeline/126) |
| 10 · Local forge and Renovate | Protected review, scoped Harbor access and initial scan verified. Final-main refresh follows documentation delivery | [Noumena PR 23](https://git.obaven.org/jdean/Noumena/pulls/23), [Homelab PR 72](https://github.com/JonTDean/homelab/pull/72), [Renovate PR 24](https://git.obaven.org/jdean/Noumena/pulls/24) |
| 11 · Rootless CI and nightly | Rootless CI, authenticated checkout, nightly artifacts and baseline comparison verified. Schedule enabled | [PR run 124](https://ci.obaven.org/repos/6/pipeline/124), [nightly run 132](https://ci.obaven.org/repos/6/pipeline/132), [nightly run 133](https://ci.obaven.org/repos/6/pipeline/133) |
| 12 · Local release | Alpha.2 published through verified draft recovery. Archives, native amd64 image and isolated ARM64 parity verified | [release tooling PR 30](https://git.obaven.org/jdean/Noumena/pulls/30), [ARM64 helper PR 31](https://git.obaven.org/jdean/Noumena/pulls/31), [failed tag run 158](https://ci.obaven.org/repos/6/pipeline/158), [published alpha.2](https://git.obaven.org/jdean/Noumena/releases/tag/v0.0.2-alpha.2), [protected release procedure](../versioning.md#game-version) |
| 13 · Current instructions | Local-first policy documented and Ver. 0.15 backlog delivered. Final evidence delivery pending | [Accepted ADR](../adr/0008-homelab-ci-woodpecker.md), [Ver. 0.15 backlog](plans/ver-0.15-backlog.md) |
| 14 · Integrated qualification | Protected canary, infrastructure deliveries and prerelease verified. Final-main Renovate follows documentation delivery | [canary PR 28](https://git.obaven.org/jdean/Noumena/pulls/28), [proof-base run 142](https://ci.obaven.org/repos/6/pipeline/142) |

## Deployment and runtime

Main run 126 verified the native amd64 server at
`cc8b9752804eff4232e9a59277b25ab1c73a90e2`. Host and container agreed on
`tick=600 hash=a5eb03d194dbcfa6`. The HTTP health check passed and
the CI verifier accepted graceful shutdown with exit 0 in 2,837 ms. An
authenticated Harbor read independently verified the index, manifest and
config hashes and confirmed the source label and UID/GID 65532. [Main run 126](https://ci.obaven.org/repos/6/pipeline/126)

- Harbor server repository `registry.internal.obaven.org/noumena/noumena-server`
- OCI index `sha256:44468df2130f52fb54594b481b2be1410c55d99e3c579c2acefe41b9168be510`
- Linux amd64 manifest `sha256:f87027c58efd6aa9f45ed5542f801ea97084be5c44eb82ba927b207d2411f976`
- Config `sha256:5bf8ff5890bfefa9534b92a5fd3419412ab623c1e535074493a2d44320c0ee93`

[Compose](../../deploy/docker/compose.yml) declares `noumena-data:/data`
with a ten-second stop grace period. The [StatefulSet](../../deploy/k8s/statefulset.yaml)
declares a 1 GiB ReadWriteOnce claim template at `/data`, health probes and
a ten-second termination grace period. Hosted CI validated three rendered
Kubernetes manifests. The image runtime test used `emptyDir` at `/data`.
Compose startup, PVC binding, volume write/remount persistence and game
save/load remain outside the observed runtime evidence.
[PR 23 run 114](https://ci.obaven.org/repos/6/pipeline/114)

## Local forge and Renovate

Gitea main required exact-head CI and DCO for PR 23, which merged normally
as `d56028f6457626f7e41332d878415d41767d2c90` after run 114 passed at
`aeab2021c84b02d39523294979bab97fc845f626`. The subsequent main CI and
image push also passed. [PR 23](https://git.obaven.org/jdean/Noumena/pulls/23),
[PR run 114](https://ci.obaven.org/repos/6/pipeline/114),
[main run 116](https://ci.obaven.org/repos/6/pipeline/116)

Flux applied the Renovate registry policy and strict SealedSecret from
Homelab commit `32f964ec700b66d15c34a9b64a37f11096304eb5`. The
Renovate network identity authenticated with its dedicated Noumena
`repository:pull` robot and retrieved the pinned OCI index
`sha256:d1ce0588104c4b51e31c19f4b23b338829751e0cdcb8c2034abea54efcc18d7e`.
Robot 6 expires **2027-03-04 16:57:17 UTC**. The project owner authorizes
rotation. The homelab operator seals the scoped replacement and verifies
Harbor access and a Renovate scan before retiring the old credential.
[Homelab PR 72](https://github.com/JonTDean/homelab/pull/72),
[Renovate GitOps commit](https://github.com/JonTDean/homelab/commit/32f964ec700b66d15c34a9b64a37f11096304eb5)

The CronJob-template qualification job
`6270837a-41d3-41e1-bca2-31b1a935f1f3` ran rootless on `obaven-omega`
and completed with exit 0 on December 4. Renovate found 129 dependency
entries across 28 files, updated PR 20 and opened PR 24.
[PR 20](https://git.obaven.org/jdean/Noumena/pulls/20),
[PR 24](https://git.obaven.org/jdean/Noumena/pulls/24),
[GitHub metadata gap](plans/ver-0.15-backlog.md#b05--unavailable-github-dependent-update-metadata)

The qualification delivery PR is titled
`fix(ci): publish verified releases and record local qualification`.
After its protected merge and successful CI and image build on the exact
main revision, run the targeted refresh for PR 24. Record the qualified
main SHA, Renovate Job UID and completion, refreshed bot head, exact-head
CI and DCO results, and the PR 20 comparison in the delivery PR
description with numbered CI run links. That evidence update leaves the
qualified Git revision intact.

## Rootless CI and nightly

Flux activated the repo-scoped clone-secret HTTPS extension from Homelab
commit `4e8ca3dff19d84101f078604727918e40a8169cb`. The live compiler
rejected a wrong image digest and an approved image used with ordinary
commands before creating workflows. PR 25 ran four authenticated clone
steps with the admitted digest
`sha256:16aab76eb98ac359839e004acbe9b33eb17862512e110fc6e0edef16d608693b`
and rootless UID 1000. It passed CI and DCO, then merged normally as
`cc8b9752804eff4232e9a59277b25ab1c73a90e2`, whose main CI and image
steps also passed. Authenticated registry readback verified its OCI index,
amd64 manifest and source label as recorded under Deployment and runtime.
[Homelab PR 71](https://github.com/JonTDean/homelab/pull/71),
[clone activation GitOps commit](https://github.com/JonTDean/homelab/commit/4e8ca3dff19d84101f078604727918e40a8169cb),
[wrong image run 119](https://ci.obaven.org/repos/6/pipeline/119),
[commands run 121](https://ci.obaven.org/repos/6/pipeline/121),
[PR 25](https://git.obaven.org/jdean/Noumena/pulls/25),
[PR run 124](https://ci.obaven.org/repos/6/pipeline/124),
[main run 126](https://ci.obaven.org/repos/6/pipeline/126)

Nightly runs 132 and 133 both checked out canonical main
`cc8b9752804eff4232e9a59277b25ab1c73a90e2`. Their clone, coverage and
benchmark pods ran on `obaven-omega` as UID 1000. Each coverage step
reported 156 tests passed and one skipped. Harbor retrieval by digest
verified the four OCI artifacts and their payloads in the Noumena project
repositories `coverage` and `perf-results`.
[First run 132](https://ci.obaven.org/repos/6/pipeline/132),
[second run 133](https://ci.obaven.org/repos/6/pipeline/133)

| Run | Coverage manifest | Performance manifest |
| --- | --- | --- |
| 132 | `sha256:7089a01fbb81c03646c47d259c590c9557e6ddd8fbb4e93fc405d4cfe721ae73` | `sha256:ab35fc39d7bfb86e1e371acc723c275017b051e70aeba45cde966907589be3bb` |
| 133 | `sha256:e474844e6a162a61bdfb9087660c7f74be60b961d7e630771108f3eb817155b8` | `sha256:2de7d8f0b0be55468f2be933a1df9366955c3712ee9f7e7a3c51bd882349dddf` |

Run 132 established the `empty-world` baseline at 159,588 ticks/s for
10,000 ticks. Run 133 retrieved that exact performance manifest and its
165,130 ticks/s passed the regression check. Cron 2 read back enabled
for `main` at 03:00 UTC daily after both runs qualified.

## Local release

The local integration passed 27 focused release tests, including
protected prepare, source/tag checks and annotated tag creation against
disposable Git repositories. PR 30 passed CI and DCO on its reviewed head
and merged at `f1fd531d34fee0dff5026c7289e59a9e3e71460a`. Main run 150
passed full CI and image verification. The authenticated Harbor readback
verified index `sha256:c19a2995e15f1da6644bfd2ecfeeb74161b72aee4f6d0238646d02a660fb1500`.
[Release tooling PR 30](https://git.obaven.org/jdean/Noumena/pulls/30),
[PR run 149](https://ci.obaven.org/repos/6/pipeline/149),
[main run 150](https://ci.obaven.org/repos/6/pipeline/150)

The ARM64 helper passed nine backend tests in PR run 152 and main run
154. PR 31 merged at `79759961280bb139013aea5a1c36383149c8f514`.
Main passed full CI and native amd64 image verification, with host
and container parity at `tick=600 hash=a5eb03d194dbcfa6`, HTTP health
and observed exit 0 after 2,189 ms. Harbor readback verified index
`sha256:c4103cb6c670618953e8e0ecc21d6f27c5b1835346ecaab39f7f7ee5ee3acaf3`
and amd64 child
`sha256:25e9094d996010a791e8c0729b1fc922afe81d88951df8cc613ce3b08de26b95`.
[ARM64 helper PR 31](https://git.obaven.org/jdean/Noumena/pulls/31),
[PR run 152](https://ci.obaven.org/repos/6/pipeline/152),
[main run 154](https://ci.obaven.org/repos/6/pipeline/154)

The alpha.1 preparation merged at
`483000735c16377ae201b73a88229ca17ae381bd` after protected review, and
main run 157 passed CI and image verification. Gitea retains annotated
tag `v0.0.2-alpha.1` with object
`434ab114b8006e903cd02e56a1b2fc7247bd6fa7` pointing to that merge.
Tag run 158 failed before building artifacts. The x86_64 archive
platform put an underscore in the Kubernetes run ID, which the DNS
label check rejected. Run 158 published no archives, Gitea release or
Harbor release image.
[Main run 157](https://ci.obaven.org/repos/6/pipeline/157),
[failed tag run 158](https://ci.obaven.org/repos/6/pipeline/158)

Reviewed source commit `5ccf001b9710b3eebd6f9999867e692fa0e94895`
uses DNS-compatible workload labels and preserves the archive platform
names. Its 114 backend tests passed. The alpha.2 preparation passed PR
CI and DCO in run 160, then merged at
`6641f8e20ea82c98f8dbbb38d8ca9e6bfbda3352`. Canonical run 161 passed
full CI and its image build. Gitea retained the annotated alpha.2 tag
object `94bf4928f7c5784026a1074cdc4a09a9c54c36ee` at that source.
[Alpha.2 PR 33](https://git.obaven.org/jdean/Noumena/pulls/33),
[PR run 160](https://ci.obaven.org/repos/6/pipeline/160),
[main run 161](https://ci.obaven.org/repos/6/pipeline/161)

Tag run 162 passed clone, gate, Linux archives and image verification.
Its final Gitea step failed after uploading all four assets because the
download validator rejected Gitea's release URL format. Reviewed
publisher fix `42c9dd089424de9d8465b55b51ded541b583cd93` accepts the
exact canonical repository, tag and filename route and passed 116
backend tests. A guarded recovery verified the original draft and
published it as prerelease ID 7. Independent readback confirmed the
published prerelease, exact tag/source/manifest marker and unchanged
attachment IDs, sizes and hashes. The recovery reused the original
builds and uploads. Tag run 162 remains failed.
[Tag run 162](https://ci.obaven.org/repos/6/pipeline/162),
[Published v0.0.2-alpha.2](https://git.obaven.org/jdean/Noumena/releases/tag/v0.0.2-alpha.2)

| Verified attachment | Gitea ID | SHA-256 |
| --- | --- | --- |
| Linux x86_64 client/server archive | 3 | `3796dd4a5de62c5e5e553399971faa83d592c57d6a2e1e7f5bb8289deca2d067` |
| Linux ARM64 server archive | 2 | `240ce833a7a04b927e2385517869ad208e3cbce57f5b070341bcd7ff10ff0b5a` |
| `release-manifest.json` | 4 | `967ff1335ff4a68810e3c1ac7b9225e6af43e014fbc979d218fd39ae449b7b0c` |
| `SHA256SUMS` | 1 | `b6c014084c215b3771dd1ce992d4204c0379412259111a5b4eace3f4f150446e` |

The downloaded archives passed content, architecture and checksum
checks. The Harbor version tag resolved to index
`sha256:97a173423662a52902ce7b3bb95576c176bbfd600cf1b689141cabba504406f4`.
Authenticated reads verified both manifest and config pairs,
including the canonical source and numeric user 65532:65532.

- Linux amd64 manifest `sha256:fd1c5322f34592bdbcb06e272a0316067d54b8e9596b7e7efe55f0caaadc1ccf`
- Linux arm64 manifest `sha256:b49164c53bde72309e22092207328834767e7f16f3dfef69da3cd4794a81044e`

The native amd64 host and image matched at
`tick=600 hash=a5eb03d194dbcfa6`. The native server passed HTTP
health and exited 0 during graceful shutdown in 2,992 ms. The tagged
ARM64 archive server and digest-pinned OCI server each ran with
SHA-verified QEMU 10.0.13 in isolated user mode on x86_64, exited 0,
and printed the same 600-tick hash. Stable Harbor `latest` was absent
before and after publication. All six Gitea tag identities matched
across recovery. [Protected release procedure](../ci.md#local-releases)

## Current instructions

The reviewed combined queue delivery includes the Ver. 0.15 backlog
through B08 and uses the owner-approved size exception for 3,746
changed lines across 32 files. CI 144 exposed a timing dependency in
a Git-backed queue test. Replacement head
`aefbb3e362ebfc9f9e1e1c851d9b7f665cd99ce9` isolates the runner clock in
the tests and leaves the canary-qualified runtime unchanged. All 108
local queue tests passed, and replacement run 146 passed CI and DCO.
PR 29 merged at `42405aee0e29ec525e6cc90889a0d5ce9a165db9` with the
queue and backlog. Main run 147 passed full CI and image verification,
with authenticated Harbor readback for index
`sha256:9e6ec450d92737220d7a6ccc1d7ef6f8342297368cc0f60745b37acb29888526`.
Final documentation delivery remains pending.
[Production PR 29](https://git.obaven.org/jdean/Noumena/pulls/29),
[initial run 144](https://ci.obaven.org/repos/6/pipeline/144),
[replacement run 146](https://ci.obaven.org/repos/6/pipeline/146),
[main run 147](https://ci.obaven.org/repos/6/pipeline/147),
[Ver. 0.15 backlog](plans/ver-0.15-backlog.md)

## Integrated qualification

The protected branch `ci/queue-proof-20261204` has its own
`queue-canary` and DCO contexts. Main retains full CI and DCO.
[Setup PR 26](https://git.obaven.org/jdean/Noumena/pulls/26),
[bootstrap rerun 131](https://ci.obaven.org/repos/6/pipeline/131),
[upstream cancellation follow-up](plans/ver-0.15-backlog.md#b08--reciprocal-cancellation-during-concurrent-woodpecker-pr-starts)

The first head of PR 28, `a5cf3201f038307653cc30a4a3f7bff738696573`,
passed DCO and failed `queue-canary` on the deliberate clone-image
receipt mismatch. A normal squash request received HTTP 405 because
required status checks had failed. The PR stayed open at the same
head and base. [Canary PR 28](https://git.obaven.org/jdean/Noumena/pulls/28),
[failing run 139](https://ci.obaven.org/repos/6/pipeline/139)

A receipt-only correction on the same PR produced passing head
`5c1e17485084ad9119ba3d3e1cea1d17e2e8abc6`. A restart preserved the
queue item while it waited for PR CI. The queue then performed a normal
squash at `22ac3c12256b732594a31c17957daec28367bd5f`. A second restart
preserved the item while it waited for that exact proof-base push.
Run 142 passed all six steps, including `queue-source`, and the queue
recorded item `mq-0001` as merged. Readback confirmed canonical main,
its protection rule and the four historical tags were unchanged.
[Passing run 141](https://ci.obaven.org/repos/6/pipeline/141),
[proof-base run 142](https://ci.obaven.org/repos/6/pipeline/142)

The production queue qualified the queue and backlog, protected release
tooling, ARM64 helper and both release-preparation merges. The published
alpha.2 prerelease completed artifact and runtime qualification. The
final-main Renovate checks follow the documentation merge and main
qualification.
