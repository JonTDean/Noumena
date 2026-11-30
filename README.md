# Noumena

Noumena is a free and open-source colony simulation written in Rust on [Bevy](https://bevyengine.org).
It is built for scale (about 1,000 pawns working, 10,000 animals, tens of thousands of growing plants and
hundreds of events at once), for fast loading, and for modding of every system, the UI and pawns. The whole
world is one continuous map with height levels, and further worlds are generated from words the player
discovers. Every world keeps living while the player is elsewhere, and dedicated servers can be self-hosted.

All of Noumena's names, art, characters and lore are original.

**Status:** v0.2 life is implemented and locally validated; release `v0.2.0` is being prepared. See the [roadmap](docs/roadmap.md), each version's
[expectation doc](docs/versions), the [architecture decisions](docs/adr), the
[versioning policy](docs/versioning.md) and the [foundation design](docs/design/2026-11-28-foundation-design.md).

Development, issues, pull requests and Linux releases live on
[Gitea](https://git.obaven.org/jdean/Noumena). Woodpecker runs automatic CI; Harbor
hosts server images. [GitHub](https://github.com/JonTDean/Noumena) is an optional
manual CI and release destination. See [the CI guide](docs/ci.md).

## Quickstart

```sh
proto use                 # installs the pinned moon version
moon run root:setup       # installs the pinned cargo and lint tools
moon run :ci              # runs exactly what CI runs
cargo run -p noumena_client
cargo run -p noumena_server -- --ticks 600 --unlimited
```

On Linux, Bevy needs ALSA, udev, Wayland and X11 development packages (for example
`pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev libx11-dev`).

## World controls

Use WASD or arrow keys to pan, the mouse wheel to zoom, and PageUp/PageDown
or `>`/`<` to change level. Space pauses/resumes; 1, 2 and 3 select simulation
speed. Escape opens the menu for New world, Save, Load and Quit. Seeds accept
numbers or stable text such as `noumena`. Saves live in the operating system's
Noumena data directory under `saves/`; the menu accepts plain filenames.

```sh
cargo run --release -p noumena_client -- --seed noumena
cargo run --release -p noumena_client --features dev -- --seed noumena
```

With `dev`, B opens a 3 × 3 breach at the cursor and one level below. This
command is unavailable in production builds. The HUD reports seed, level,
speed and server status. A damaged saved input pauses the world; use Load or
New world to recover. Save output errors are shown in the menu.

To measure actual rendered frames, use `--bench-view 30 --bench-out /tmp/view.json`
and optionally `--bench-screenshot /tmp/view.png`. The client waits for the
full default view and warmup before measuring. Headless performance results
can import this JSON with `noumena-perf run --include /tmp/view.json`.

## Release preparation

Prepare a release for review with `noumena-release prepare <version> --no-tag`.
After its commit is merged, `noumena-release tag <version>` fetches
Gitea's main branch, validates the committed manifest/checklist, and
creates an annotated local tag only when HEAD matches. An explicit `--remote`
selects another reviewed source when needed. These commands never push. A preparation
failure may leave local manifest, lockfile or changelog edits for inspection.
Actual publication remains an explicitly authorized release operation.

## Licensing

- **Code:** GNU AGPL-3.0-or-later, with the [Noumena Mod Exception](LICENSE-EXCEPTION.md). Mods that use
  only the published mod interfaces may use any licence, including commercial ones.
- **Base-game content and documentation:** CC-BY-SA-4.0.
- **Mod SDK** (from v0.3): MIT OR Apache-2.0.

[docs/licensing.md](docs/licensing.md) explains this for contributors, mod authors and server hosts.
Contributions are accepted under the [Developer Certificate of Origin](CONTRIBUTING.md#developer-certificate-of-origin).
