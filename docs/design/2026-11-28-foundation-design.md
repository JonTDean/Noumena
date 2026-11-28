# Noumena — Foundation, Architecture Baseline & Roadmap Design

- **Date:** 2026-11-28
- **Status:** Approved by the owner on 2026-11-28. The project was renamed from its
  working title "RustWorld" to **Noumena** on approval, and the CI section was updated
  after a survey of the homelab.
- **Covers:** the pre-development phase (v0.0): repository scaffold, build flow, CI,
  tagging and releases, testing, licensing, contributor baseline, the roadmap and the
  per-version expectation docs. It also records the architecture decisions that the
  scaffold and roadmap depend on. It does not design gameplay systems; each version's
  expectation doc does that when its milestone starts.

---

## 1. Intent

Noumena is a free and open-source colony simulation written in Rust on Bevy, licensed
AGPL-3.0, in the genre of RimWorld and Dwarf Fortress. Its names, art, characters, lore
and UI look are all original. Nothing is copied from RimWorld, Dwarf Fortress or .hack.

It exists to do five things the genre does badly or not at all:

1. **Scale.** About 1,000 pawns working, 10,000 animals, tens of thousands of growing
   plants and hundreds of events at once. Emergent outcomes come from those systems
   affecting each other. Bevy's ECS is the backbone.
2. **Fast loading.** Startup and save loads take seconds, and CI tracks them as numbers.
3. **Modding as a core feature.** A dedicated, easy-to-use API that reaches every system,
   the UI, and pawns down to their looks, animations and subsystems. Mod authors may
   license and sell their mods however they like.
4. **One continuous world, plus more worlds.** There is no small colony tile: the whole
   world is one map with height levels, from deep underground through the surface to
   the sky. Players reach further worlds through a gate they build. They enter 1–10
   words they've found during play, and those words always generate the same world.
   Every world keeps living while the player is elsewhere, the way Dwarf Fortress does:
   colonies keep working and ecosystems keep changing.
5. **Multiplayer with self-hosting.** Users host dedicated servers themselves, using
   Docker images and Kubernetes manifests the project provides. Each player runs their
   own colony in shared worlds. Co-op on a single colony is a server setting. Large
   many-player servers are a later goal, and the architecture must not rule them out.

This phase builds none of the gameplay. It builds the base everything else stands on, so
that from the first gameplay commit every change is formatted, linted, tested, checked
against the structural limits, licence-checked, benchmarked, and releasable by tag.

## 2. Goals, non-goals, anti-goals

### 2.1 Goals of this phase (v0.0)

- One command, `moon run :ci`, runs locally exactly what CI runs.
- A Cargo workspace whose crate boundaries match §5. It has headless simulation crates,
  a headless dedicated server, a client and the governance tool.
- A minimal end-to-end path. The server binary ticks an empty, deterministic world and
  reports a state hash. The client opens a window and runs the same simulation through
  an in-process local server.
- CI on GitHub Actions and on the homelab's Woodpecker. Both are thin wrappers around the
  same moon tasks.
- A tag-driven release flow. It produces client builds for Linux, Windows and macOS,
  server binaries, and a multi-arch server container image.
- A testing baseline: unit, integration, determinism, smoke, benchmark, structural
  governance, and licence and advisory checks.
- Licensing in place:
  - code: AGPL-3.0-or-later plus a mod exception;
  - assets: CC-BY-SA-4.0;
  - mod SDK: MIT OR Apache-2.0;
  - the whole repo REUSE-compliant.
- Contributor baseline: README, CONTRIBUTING (DCO and Conventional Commits),
  CODE_OF_CONDUCT, SECURITY, and issue and PR templates.
- `docs/roadmap.md`, plus one expectation doc per version from v0.0 to v1.0, each with
  measurable exit criteria.
- An architecture decision record (ADR) for every decision in §4.

### 2.2 Non-goals of this phase

- Gameplay systems, world generation, any rendering beyond a placeholder, real
  networking, the WASM mod host, and any art.
- Publishing to crates.io, Steam, itch.io or Flathub.
- Making the GitHub repository public. The owner decides when.
- Code signing of client builds. Builds stay unsigned before 1.0.

### 2.3 Anti-goals

Any of these would make the project a failure, even if it technically works:

- Copying another game's names, art, lore, characters or UI look.
- Hitting scale targets by removing what makes the simulation emergent, such as
  freezing worlds no player is in.
- A base game that goes around the public mod API for its gameplay content and rules.
- CI that behaves differently from local builds.
- Load time or tick performance getting worse without anyone noticing.
- Process so heavy that it slows a small team down more than it protects it.

## 3. Constraints

- **Toolchain:**
  - Rust stable 1.94, pinned in `rust-toolchain.toml`, with edition 2024.
  - `moon` 2.6 as the task runner, pinned through proto's `.prototools`.
  - `cargo-nextest` for tests.
  - Podman is the local container engine; `docker` is an alias to it.
- **Engine:** Bevy 0.20.x, pinned. It is upgraded deliberately, once per Bevy release, as
  a roadmap task.
- **Remotes:**
  - `gh` is GitHub `JonTDean/RustWorld`, to be renamed `JonTDean/Noumena`. It is the
    primary remote and is currently private.
  - `gitea` is `git@git.obaven.org:jdean/Noumena.git`, which is still to be created.
- **Homelab** (surveyed on 2026-11-28). The details are in `docs/private/homelab.md`,
  which is gitignored, so internal hostnames and topology stay out of the public repo:
  - **Gitea 1.22** at `git.obaven.org`, with Gitea Actions **turned off**.
  - **Woodpecker CI v3.15** at `ci.obaven.org`:
    - it is linked to Gitea and runs pipelines as Kubernetes pods;
    - it runs one workflow at a time on the CI-lane nodes, one of which is the owner's
      workstation;
    - an admission policy rejects any CI pod that doesn't set
      `allowPrivilegeEscalation: false`.
  - **Harbor** is the image registry. Existing pipelines push to it with Kaniko, using
    Woodpecker secrets.
  - **Moon remote cache:** an in-cluster remote cache is available.
  - **Reachability:** `git.obaven.org` and `ci.obaven.org` are public over HTTPS. Git over
    SSH works only on the LAN.
  - **Conventions to reuse** come from the owner's other pipelines:
    - a rootless moon CI image kept in Harbor;
    - checkouts rewritten to the in-cluster Gitea service;
    - Renovate run as a Woodpecker cron job.
  - **Public-repo rule:** the pipelines read internal values (registry host, cache URL,
    in-cluster Gitea URL, Harbor CA) from Woodpecker secrets. The only exception is the
    CI image reference in `image:` fields, because Woodpecker can't take those from a
    secret.
- **Structural governance** comes from `.agents/skills/structural-governance/SKILL.md`.
  CI enforces it, with no exemptions inside governed roots:
  - Each governed directory has 0–3 direct child directories and 1–4 direct source
    files.
  - No source file has more than 200 SLOC. Blank lines and comment-only lines don't
    count. A line with code and a trailing comment counts once.
  - **Governed roots (my call):** every directory tree of first-party Rust source. That
    means each workspace package's `src/`, `tests/`, `benches/` and `examples/` trees,
    including the governance tool's own. Manifests, config, docs, data and asset
    packages, and generated files are not source. The checker's tests record this
    definition.
- **Reference hardware for performance budgets (my call):** the owner's workstation, an
  Intel i9-7980XE (18 cores, 36 threads) with 62 GB RAM and an RTX 3090. A player
  minimum spec is set in v0.9.
- **Linux system packages for Bevy** (ALSA, udev, Wayland, X11) are installed locally. CI
  installs them.

## 4. Approaches and decisions

### 4.1 Engine: Bevy (owner's decision)

Amethyst was the first engine considered, but it was archived in 2022. Bevy is its
effective successor and is actively maintained.

### 4.2 View: 2D top-down with height levels from day one (owner's decision)

| Option | Trade-off |
|---|---|
| 2D top-down, one layer | Cheapest to draw and easiest art for modders. No digging down or building up. |
| **2D top-down with height levels** | Mining, caves and multi-storey buildings. Pathfinding is harder, and there are several times as many tiles. |
| 3D or isometric | The most visual flair. Much harder for modders, and costly at this entity count. |

The owner chose height levels up front, so they don't have to be retrofitted later.

### 4.3 Multiplayer shape (owner's decision)

| Option | Trade-off |
|---|---|
| Co-op in one colony | Simplest to build. Two players can give conflicting orders. |
| **Separate colonies in shared worlds** | The most emergent option, and the best use of persistent worlds. Needs factions, ownership and diplomacy. |
| Large MMO-like servers | The hardest. Bandwidth has to be weighed against how much each player can see. |

The chosen shape is separate colonies, with co-op on one colony as a server setting.
Large servers are a later goal. The first multiplayer release targets 2–8 players.

### 4.4 Mod runtime: data packages plus sandboxed WASM (my recommendation, refined after a GPT review)

| Option | Gains | Costs |
|---|---|---|
| **A. Data packages + WASM (Wasmtime + WIT)** | Sandboxed, so a server can send mods to its players. Mods ship compiled, so authors can sell them without releasing source. Works with any language that compiles to WASM. The interface is independent of Bevy's internals. | Calls across the sandbox boundary are expensive, so the API must work in batches. The sandbox and determinism need deliberate configuration. More engine work up front. |
| B. Data packages + Lua | Easiest for modders, and familiar. | Slower, and its memory-cleanup pauses hurt at 10,000-entity scale. Mods ship as readable source. Sandboxing has to be done by hand. |
| C. Native plugins | Full speed. | Surviving game updates needs a deliberately versioned C ABI, because Rust's own ABI isn't stable. There's no sandbox, so a server can't safely push plugins to players. That makes them a trust and distribution problem. |
| D. Separate processes talking over a protocol | No ABI to keep stable. | Inter-process overhead, harder deployment, and OS sandboxing work. Kept for trusted tools and integrations. |

**Chosen: A** for all third-party mods, with a Rust SDK first. The client, the server and
the performance-critical engine services are native Rust. Those services are the ECS,
world storage, pathfinding, spatial queries, networking and rendering. Lua or another
scripting language may later be offered on top, as a WASM mod.

These rules shape the mod API and are carried into the roadmap:

- **The contract is WIT, not Bevy.** Bevy types never appear in the public interface. The
  WIT interface defines the contract and has its own version number.
- **Mods work in batches.** A mod receives batches of the component data and events it
  needs, and returns batches of commands that the host validates. The whole world is
  never copied into a mod each tick.
- **Expensive work stays in the host.** Pathfinding and spatial queries are native host
  services that mods call.
- **Mods get the full lifecycle.** That means persistent state, explicit scheduling
  dependencies, and save migrations.
- **Server and client are separate mod surfaces.** Server-authoritative behaviour is one;
  client presentation and UI are the other.
- **The sandbox is configured, not assumed:**
  - no filesystem or network access by default;
  - memory limits;
  - interruption by epoch or fuel;
  - bounded host calls. Wasmtime's memory limiter doesn't cover allocations made by
    host functions, so each host function bounds its own.
- **Determinism is configured, not assumed:**
  - NaN canonicalisation;
  - no threads or relaxed SIMD inside mods;
  - randomness and time only through host imports.
- **The base game uses the public API.** Its content and rules go through it. Whether its
  rules run as WASM, or as native code built against the same SDK, is decided by the
  v0.3 benchmark spike.
- **"Easy to use" is a deliverable**, not a hope. It means a project template, an
  `noumena-mod` command-line tool (new, build, package, test), hot reload in dev mode, and
  documentation.

### 4.5 Where builds and releases live: GitHub primary, Gitea mirror (owner's decision)

Option B made Gitea the primary home and GitHub a read-only mirror. That gives full
control, but it stops contributors opening PRs where they find the project.

**Chosen: A.**

- **GitHub** hosts PRs, issues and releases.
- **Gitea** mirrors GitHub. Woodpecker runs the same moon tasks on the owner's Kubernetes
  cluster and pushes the server image to Harbor.

Gitea pulls changes in from GitHub. §6.4 has the details.

### 4.6 Boundary between the simulation and Bevy (the one sensible approach)

- The simulation crates depend only on `bevy_ecs` and `bevy_app`, with no rendering.
- The dedicated server is the simulation built without graphics.
- The client adds rendering and UI. Single-player runs through an in-process local
  server, so there is only one way the game runs.

Two alternatives were dropped:

- **A custom ECS separate from Bevy.** It would duplicate Bevy's scheduler and need a
  layer to keep the two in sync.
- **Simulation inside the client app.** A dedicated server would then mean a rewrite.

## 5. Architecture baseline (what the scaffold encodes)

- **Simulation:**
  - It runs on a fixed tick, separate from the frame rate.
  - The same binary, seed and inputs always produce the same state hash.
  - Randomness comes from seeded streams derived per system.
  - Nothing depends on hash-map iteration order.
  - Simulation schedules are built with Bevy's ambiguity detection set to error.
  - Bit-for-bit determinism across platforms isn't required, because the server is
    authoritative, but nothing may rule it out.
- **World:**
  - Each world is a 3D grid of chunks along x, y and z.
  - Chunks are the unit of loading, saving, network replication and simulation detail.
  - Each world has a fixed height range.
  - v0.1 sets the chunk dimensions.
- **Simulation detail tiers:**
  - **active:** full detail near pawns and players;
  - **ambient:** less frequent updates elsewhere in the same world;
  - **background:** aggregate models for worlds no player is in.

  Every system declares how it degrades. Active and ambient arrive in v0.2, background
  in v0.7.
- **Pathfinding:** works at two scales, regions within a level plus the stairs, ramps and
  holes that link levels. Arrives in v0.2.
- **Saves:**
  - chunked, compressed and versioned binary files, with migrations;
  - chunks load on demand;
  - v0.1 picks the format crate by benchmark.
- **Networking:**
  - The server is authoritative. Each client receives only what it is viewing.
  - v0.6 picks the library (bevy_replicon or lightyear) with a spike.
  - The server's handshake advertises the URL of its source code, and the client
    displays it. That builds AGPL §13 compliance in.
- **Version numbers:** there are four independent ones, documented in
  `docs/versioning.md`:
  - the game (SemVer);
  - the mod API (the WIT package version);
  - the save format (an integer);
  - the network protocol (an integer).

## 6. The scaffold

### 6.1 Layout

```
Noumena/
├── Cargo.toml                  # workspace: shared version, workspace lints, pinned deps
├── rust-toolchain.toml         # 1.94 stable + rustfmt, clippy
├── .prototools                 # pins moon
├── .moon/                      # moon workspace, toolchain and shared task config
├── crates/
│   ├── noumena_core/                # tick, ids, seeded RNG streams, state hashing
│   ├── noumena_sim/                 # headless SimPlugin: fixed-tick schedule, determinism guards
│   ├── noumena_server/              # bin: dedicated headless server (--seed, --ticks, config)
│   └── noumena_client/              # bin: Bevy client, embeds a local server
├── tools/
│   └── governance/             # structural-governance checker (Rust)
├── content/
│   └── base/                   # base-game data package (manifest only at v0.0)
├── deploy/
│   ├── ci-image/               # Containerfile for the rootless Noumena CI image
│   ├── docker/                 # Dockerfile.server, compose.yml
│   └── k8s/                    # kustomize base: StatefulSet, Service, PVC, ConfigMap
├── docs/
│   ├── roadmap.md
│   ├── versions/               # TEMPLATE.md, v0.0.md … v1.0.md
│   ├── adr/                    # architecture decision records
│   ├── design/                 # this document and later designs
│   ├── perf/                   # reference-hardware.md, budgets.toml
│   ├── versioning.md
│   └── licensing.md
├── LICENSES/                   # REUSE licence texts
├── LICENSE                     # AGPL-3.0-or-later
├── LICENSE-EXCEPTION.md        # Noumena Mod Exception (draft)
├── REUSE.toml
├── deny.toml  cliff.toml  rustfmt.toml  renovate.json
├── .editorconfig  .gitignore  .gitattributes
├── .github/                    # workflows/, ISSUE_TEMPLATE/, PULL_REQUEST_TEMPLATE.md, CODEOWNERS
├── .woodpecker/                # ci.yaml, release.yaml, nightly.yaml (homelab CI)
├── README.md  CONTRIBUTING.md  CODE_OF_CONDUCT.md  SECURITY.md  CHANGELOG.md
└── .agents/                    # existing
```

Other crates (world, save, net, mod host, mod SDK, bench) are created by the version that
first needs them, and the roadmap names them. There are no placeholder crates.

### 6.2 Tasks (moon)

| Task | Runs |
|---|---|
| `fmt` | `cargo fmt --check` |
| `lint` | `cargo clippy --workspace --all-targets -- -D warnings`, with workspace lints in `Cargo.toml` |
| `test` | `cargo nextest run --workspace`, then `cargo test --doc` |
| `governance` | the governance tool over all governed roots |
| `deny` | `cargo-deny`. Checks licences compatible with AGPL-3.0-or-later (once the mod SDK exists, its dependencies must be permissive only), plus advisories, bans and sources. |
| `reuse` | `reuse lint` |
| `lint-infra` | actionlint, hadolint and kubeconform |
| `smoke` | Runs the server binary with `--seed 42 --ticks 600`. It must exit 0 and print a state hash, and running it twice gives the same hash. |
| `bench` | criterion micro-benchmarks, plus the scale-scenario harness, which writes JSON |
| `image` | builds the server container image and smoke-tests it |
| `ci` | `fmt`, `lint`, `test`, `governance`, `deny`, `reuse`, `lint-infra`, `smoke` |
| `release` | bump, changelog and tag (see §6.5) |

Git hooks are managed through moon's VCS hooks:

- **pre-commit** runs `fmt` and `governance`;
- **commit-msg** checks for Conventional Commits and a DCO sign-off.

### 6.3 Testing baseline

- **Unit and integration tests** run with nextest. Doctests run separately.
- **Determinism test** in `noumena_sim`: run N ticks twice with the same seed and require
  identical state hashes. A different seed must give a different hash.
- **Smoke tests** cover the server binary and the container image.
- **Client:** it compiles in CI, and a headless smoke test (no window) runs the app for N
  updates.
- **Property tests** (proptest) are available from the start. They're used for core types
  now, and for world storage from v0.1.
- **Governance tool self-tests** cover:
  - its counting, and the boundary of what it governs;
  - Rust comment syntax: line, nested block and doc comments, strings containing comment
    markers, and raw strings;
  - every limit exactly at the boundary (1 and 4 files, 3 directories, 200 SLOC) and one
    step past it.
- **Benchmarks:** this phase delivers the harness and a trivial scenario. Budgets live in
  `docs/perf/budgets.toml`, keyed by version. Benchmarks run in two places:
  - **Regression tracking:** a nightly Woodpecker job pinned to the reference machine (a CI-lane node) compares
    results with that node's previous baseline and flags slowdowns. It doesn't gate PRs,
    because other homelab workloads on that node make the numbers noisy.
  - **Budget checks:** `moon run :bench` on the reference machine checks results against
    the budgets. Every milestone's exit checklist includes passing it, with the results
    committed to `docs/perf/`.
- **Coverage:** cargo-llvm-cov reports coverage but doesn't gate.
- **Snapshot tests and fuzzing:** insta and cargo-fuzz are added for the save and
  protocol formats once those exist.

### 6.4 CI

- **GitHub Actions** (`.github/workflows/`):
  - `ci.yml` runs on PRs and on main. It runs `moon run :ci` on Linux, a build check on
    Windows and macOS, and a DCO check.
  - `release.yml` runs on tags.
  - `nightly.yml` runs benchmarks, coverage and a full platform build.
- **Woodpecker** (`.woodpecker/`) is the homelab CI. Gitea Actions stays off.
  - **Pipelines:**
    - `ci.yaml` runs on every push and calls the same `moon run :ci`.
    - `release.yaml` runs on tags. It builds the server image with Kaniko and pushes it
      to Harbor.
    - `nightly.yaml` runs on a cron, with benchmarks pinned to the reference machine.
  - **Following the homelab's conventions:**
    - every step sets `allowPrivilegeEscalation: false`;
    - checkouts are rewritten to the in-cluster Gitea service;
    - moon uses the in-cluster remote cache;
    - steps run on a rootless Noumena CI image in Harbor, with Rust 1.94, moon and the
      Bevy Linux packages baked in, so pipeline pods never run apt-get.
  - **Resources:** Bevy builds need more memory than the owner's existing pipeline limits allow. The
    plan sets requests and limits for that.
  - **Keeping the two CIs equal:** both are thin wrappers around moon tasks, so the logic
    isn't duplicated. A test checks that both CI definitions call the same `:ci` task.
- **Getting commits to Gitea:** `jdean/Noumena` on Gitea is a pull mirror of GitHub.
  Mirroring a private repo needs a GitHub token.
  - Woodpecker starts on Gitea push webhooks. The builder verifies that a mirror sync
    fires them on Gitea 1.22.
  - **Fallback 1:** a GitHub Actions step pushes to Gitea over HTTPS. That works because
    `git.obaven.org` is public through Cloudflare.
  - **Fallback 2:** push to both remotes locally.
- **Caching:** rust-cache on GitHub. On Woodpecker, the moon remote cache plus a cargo
  cache volume.
- **Dependency updates:** Renovate runs against GitHub, where PRs happen. Bevy and its
  ecosystem crates are grouped and held back for deliberate upgrades.

### 6.5 Tagging and releases

- **Versioning:**
  - SemVer, with one workspace version for every crate until 1.0.
  - Before 1.0, each minor version is a roadmap milestone (v0.1.0, v0.2.0, and so on).
  - Patch versions are fixes.
  - Pre-releases for playtests are tagged `-alpha.N` or `-beta.N`.
- **Commits and changelog:**
  - Commit messages follow Conventional Commits.
  - PRs are squash-merged, with titles that follow Conventional Commits.
  - git-cliff generates `CHANGELOG.md`.
- **Cutting a release:** `moon run :release -- <patch|minor|major|prerelease>` does it in
  one command:
  - bumps the version;
  - regenerates the changelog;
  - commits `chore(release): vX.Y.Z`;
  - creates the annotated tag `vX.Y.Z`.

  Pushing the tag publishes the release. The builder chooses the tool (cargo-release or
  release-plz).
- **Release gate:** this links the roadmap to tagging.
  - Any tag `vX.Y.Z` requires `docs/versions/vX.Y.md` to exist.
  - A tag that isn't a pre-release also requires every box in that doc's exit checklist
    to be ticked.
- **Release artifacts:**
  - the client for Linux x86_64, Windows x86_64 and macOS aarch64;
  - server binaries for Linux amd64 and arm64;
  - a multi-arch server image on ghcr.io, plus an amd64 image in Harbor
    (project `noumena`, image `noumena-server`) for the owner's cluster;
  - `SHA256SUMS`;
  - release notes taken from the changelog.

### 6.6 Deployment files

- **`deploy/docker/Dockerfile.server`:** a multi-stage build with a cached dependency
  layer, a slim runtime that runs as non-root, a volume for saves, configurable ports and
  a healthcheck.
- **`deploy/docker/compose.yml`:** self-hosting in one command.
- **`deploy/k8s/`:** a kustomize base with a StatefulSet that has a PVC for saves, a
  Service, and a ConfigMap for server config. A Helm chart comes in v0.6, once the server
  has real configuration.

At v0.0 the server only ticks. These files exist now so that they're tested from the
start.

### 6.7 Licensing and contribution

- **`LICENSE`:** AGPL-3.0-or-later (my call). "Or later" lets the project move to a
  future AGPL version without asking every contributor, which matters because there is
  no CLA.
- **`LICENSE-EXCEPTION.md`:** an additional permission under AGPL §7, named the Noumena
  Mod Exception.
  - A work that interacts with Noumena only through the published mod interfaces (the
    WIT definitions, the data-package formats and the SDK) is not a covered work. It may
    use any licence, including proprietary and commercial ones.
  - A mod that bundles or modifies base-game assets is still bound by CC-BY-SA-4.0 for
    those assets.
  - The text is a draft. A qualified lawyer must review it before v1.0.
- **Mod SDK crate and WIT files:** MIT OR Apache-2.0, so mod authors never depend on
  AGPL code.
- **Base content** (`content/**`, meaning art, audio, text and data definitions):
  CC-BY-SA-4.0.
- **REUSE:** a `LICENSES/` directory, plus `REUSE.toml` mapping each path to its licence.
  CI runs `reuse lint`.
- **Contributions:** DCO sign-off, with no CLA. CI checks it.
- **`docs/licensing.md`:** explains all of this in plain language for contributors, mod
  authors and people hosting servers.

### 6.8 Repository baseline

- **Docs:** README; CONTRIBUTING; CODE_OF_CONDUCT (Contributor Covenant 2.1); SECURITY
  (private vulnerability reporting).
- **Issue and PR templates:**
  - issue templates for bugs, features, performance regressions and mod-API requests;
  - a PR template whose checklist includes the impact on version docs.
- **Repository config:** CODEOWNERS, `.editorconfig`, `rustfmt.toml`, `.gitignore` and
  `.gitattributes`. Whether to use Git LFS is decided when the first assets arrive, in
  v0.1.
- **ADRs** live in `docs/adr/`. There's one per decision in §4, plus one for the
  licensing scheme.
- **Repository settings change only with the owner's confirmation.** That covers changes
  on GitHub or Gitea such as branch protection, required checks and mirror setup.

## 7. Roadmap

### 7.1 The version expectation doc (`docs/versions/TEMPLATE.md`)

Every version doc has these sections:

- **Status:** planned, in progress, or released (with a date).
- **Theme:** one paragraph, naming which pillars from §1 the version advances.
- **In scope** and **Out of scope.**
- **Deliverables.**
- **Acceptance criteria:** each one testable, and naming the test, benchmark or demo that
  proves it.
- **Performance budgets:** numbers measured on the reference hardware.
- **Version changes:** game, mod API, save format and protocol.
- **New crates.**
- **Risks and open questions.**
- **Exit checklist:** tick boxes, which the release gate reads.

Near versions are fully detailed. Distant versions have the same sections with
provisional numbers, refined when their milestone starts. A version's scope changes only
through a PR to its doc.

### 7.2 Versions

| Version | Theme | Key exit criteria (provisional) |
|---|---|---|
| **v0.0 Foundation** | This design. | `moon run :ci` passes locally, on GitHub and on Gitea. Tagging v0.0.1 publishes every artifact. The server image runs and reports a state hash. The determinism test passes. |
| **v0.1 World & simulation core** | A 3D chunked world with height levels. Seeded world generation for a single world. A deterministic fixed-tick simulation. Terrain rendered by level, with camera and level navigation. Save/load format v1. The performance harness running against real budgets. The base tick rate is set. | A world is generated and rendered. Saving and loading round-trips to an identical state hash. A cold start reaches the main menu in ≤ 5 s. Budgets are set for v0.2 onward. |
| **v0.2 Life at scale** | Plants. Animals with needs and wandering. Pathfinding at two scales across levels. A spatial index. The active and ambient detail tiers. | 10,000 animals and 50,000 plants at the target tick rate on the reference machine. |
| **v0.3 Mod API foundations** | Data packages. The Wasmtime host. WIT API v0, with batched queries and commands, host services, mod state and scheduling. Sandbox limits. Base content moved into the `content/base` package. The SDK, the `noumena-mod` tool, a template and hot reload. A benchmark spike with 1,000 synthetic pawns, 10,000 animals and several mods running. | The spike report decides whether base rules run natively or as WASM. A sample mod adds a creature and a system. A misbehaving mod is isolated without crashing the simulation. |
| **v0.4 Pawns & work** | Pawns with needs, skills and moods. A job system with work priorities. Construction, mining across levels, hauling and stockpiles. Moddable pawn looks and animations, using layered sprites and animation definitions. A basic orders UI. All of it built through the mod API. | 1,000 pawns working at the target tick rate. |
| **v0.5 Events & emergence** | An event system with hundreds of events at once. Weather, fire and disease. Interactions between ecosystems. An event director of original design. Moddable UI extension points. | 200 concurrent events within budget. Documented emergent chains of events that can be reproduced from a seed. |
| **v0.6 Multiplayer** | Real network transport and the dedicated server. Separate colonies and factions, with co-op as a setting. Clients receive only what they view. The server's source URL in the handshake. A Helm chart and hosting docs. | 8 players on a self-hosted server, using both compose and Kubernetes. Tests for desync and for rejoining. |
| **v0.7 Many worlds** | Researching and building the gate. Discovering words. Generating a world from 1–10 words, where the words shape its traits and its seed. The background detail tier. Travel between worlds. Saves that hold several worlds. | The same words always produce the same world. A set number of background worlds keep progressing within budget. |
| **v0.8 Factions & conflict** | AI factions, trade and diplomacy. Raids and combat. Relations between players. | Defined when v0.7 closes. |
| **v0.9 Stabilisation** | A content and balance pass. A release candidate for mod API 1.0. Save compatibility guarantees. Localisation, accessibility, a minimum hardware spec and performance hardening. | The API release candidate is frozen. Saves from v0.9 load in 1.0. |
| **v1.0 Release** | Mod API 1.0 with a compatibility policy. The licence exception reviewed by a lawyer. Public release channels. | The full v1 scenario (below) meets the v1 budgets. |
| **After 1.0** | Large servers, mods in other scripting languages running on WASM, and more. | — |

**Provisional v1 budgets**, refined in v0.1 once the tick rate is set:

- **Scenario:** 1,000 pawns, 10,000 animals, 50,000 plants and 200 concurrent events in
  the world the player is in, with background worlds also running.
- **Speed:** the scenario sustains 3× game speed on the reference machine.
- **Startup:** a cold start reaches the main menu in ≤ 5 s.
- **Loading:** a v1-scale save loads in ≤ 10 s cold and ≤ 3 s warm.

## 8. Left to the builder

- Exact crate names (proposed as `noumena_*`), moon 2.x config details, and the details of the
  workflow files.
- The release tool (cargo-release or release-plz), the commit-message linter, and how
  the governance tool counts SLOC (the tokei library or a hand-written lexer). The tool
  has to stay within its own limits.
- Whether a Gitea 1.22 pull-mirror sync fires the push webhooks Woodpecker needs. Verify
  it; if it doesn't, use the fallbacks in §6.4.
- The container base image, the caching strategy, and the CI runners and matrix.
- The benchmark framework (criterion or divan) and the shape of the scale-scenario
  harness.
- The wording of ADRs and version docs, within the bounds of §7.
- The headless approach for the client smoke test in Bevy 0.20.

## 9. Calls made without an explicit owner decision

1. AGPL-3.0-**or-later** rather than -only (§6.7).
2. DCO rather than a CLA (§6.7).
3. One workspace version until 1.0, and four independent version numbers (§5, §6.5).
4. Platforms: the client on Linux x86_64, Windows x86_64 and macOS aarch64; the server on
   Linux amd64 and arm64 (§6.5).
5. Governed roots cover the Rust source trees of every package. The workspace's container
   directories aren't governed (§3).
6. The owner's workstation is the reference machine for performance budgets. CI runners
   only track regressions (§3, §6.3).
7. The release gate is tied to each version doc's exit checklist (§6.5).
8. The order of the roadmap: the mod API (v0.3) before pawns (v0.4), multiplayer at
   v0.6, many worlds at v0.7 (§7.2).
9. Renovate for dependencies, REUSE for licence bookkeeping, and moon-managed git hooks
   (§6.2, §6.4, §6.7).
10. Design docs live in `docs/design/`.
