# Noumena

Noumena is a free and open-source colony simulation written in Rust on [Bevy](https://bevyengine.org).
It is built for scale (about 1,000 pawns working, 10,000 animals, tens of thousands of growing plants and
hundreds of events at once), for fast loading, and for modding of every system, the UI and pawns. The whole
world is one continuous map with height levels, and further worlds are generated from words the player
discovers. Every world keeps living while the player is elsewhere, and dedicated servers can be self-hosted.

All of Noumena's names, art, characters and lore are original.

**Status:** pre-alpha — v0.0 foundation. See the [roadmap](docs/roadmap.md), each version's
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

## Licensing

- **Code:** GNU AGPL-3.0-or-later, with the [Noumena Mod Exception](LICENSE-EXCEPTION.md). Mods that use
  only the published mod interfaces may use any licence, including commercial ones.
- **Base-game content and documentation:** CC-BY-SA-4.0.
- **Mod SDK** (from v0.3): MIT OR Apache-2.0.

[docs/licensing.md](docs/licensing.md) explains this for contributors, mod authors and server hosts.
Contributions are accepted under the [Developer Certificate of Origin](CONTRIBUTING.md#developer-certificate-of-origin).
