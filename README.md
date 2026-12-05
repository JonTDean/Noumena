<p align="center">
  <img src="docs/art/noumena-logo.png" alt="Noumena" width="460">
</p>

<p align="center"><strong>A small home. A living world.</strong></p>

<p align="center">
  <a href="#try-it">Try it</a> ·
  <a href="docs/roadmap.md">Roadmap</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

![Concept art: a small colony among wooded terraces, with a stone gateway overlooking another landscape.](docs/art/noumena-key-art.webp)

*Concept artwork. Noumena is in early development; this is not a gameplay screenshot.*

Noumena is a **free, open-source colony simulation** about making a home in a living world.

We're building toward:

- **A world with depth.** Forests, wildlife, caves, and colonies that grow across height levels.
- **Room for your ideas.** Mods for systems, characters, and UI—including commercial mods.
- **More to discover.** Other worlds that keep living, and shared play on self-hosted servers.

## Try it

From a source checkout with Rust and the [system dependencies](docs/getting-started.md) installed:

```sh
cargo run --release --locked -p noumena_client
```

The first build takes a while. Features depend on the branch you're running.

**[Setup & controls →](docs/getting-started.md)**

**[Explore the character workshop →](docs/art/game/procedural/README.md)**

## Get involved

Help with code, art, testing, or documentation. Start with the [contributor guide](CONTRIBUTING.md).
Development, issues, and Linux releases live on [Gitea](https://git.obaven.org/jdean/Noumena).
[GitHub](https://github.com/JonTDean/Noumena) is an optional CI and release destination; see the [CI guide](docs/ci.md).

Built with **Rust + Bevy**. Code: **AGPL-3.0-or-later with the Noumena Mod Exception**.
Content and documentation: **CC BY-SA 4.0**. Mod SDK: **MIT OR Apache-2.0**. [Licensing details](docs/licensing.md).
