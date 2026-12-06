# Getting started

Noumena is in early development. These instructions build the source checkout you have;
different branches may contain different features. The artwork in the README is concept art.

## Run the game

Install [Rust through rustup](https://rustup.rs/), then open a terminal in the repository.
Rustup uses the toolchain pinned in `rust-toolchain.toml`.

On Debian or Ubuntu, install the Linux development libraries first:

```sh
sudo apt install build-essential pkg-config libasound2-dev libudev-dev \
  libwayland-dev libxkbcommon-dev libx11-dev
```

Launch the client:

```sh
cargo run --release --locked -p noumena_client
```

The first build downloads and compiles dependencies. Later launches reuse the build.
The binaries include the validated base package.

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

## Create a Rust mod

Desktop release archives include `noumena-mod`. From a source checkout, install it with
`cargo install --locked --path crates/noumena_mod_cli`. Install rustup for the platform
that will compile the guest. The generated project selects the pinned Rust toolchain and
its `wasm32-unknown-unknown` target.

```sh
noumena-mod new "Moss hare"
noumena-mod build "Moss hare"
noumena-mod package "Moss hare" --output moss-hare.tar
noumena-mod test moss-hare.tar
```

The project contains the SDK, WIT interfaces, licence texts and a species definition.
The example system writes the current tick into its private state. Edit `src/lib.rs`
to change its behaviour. Give your package and its definitions and systems a unique
namespace in `package.toml` and `creature.toml`. Cargo fetches public Rust dependencies
on the first build and records the resolution in `Cargo.lock`.

`build` writes the admitted component to the path declared in `package.toml`. For a
presentation-only crate declare `client`. When the manifest declares both interfaces,
select `--world server` or `--world client`. For a separate guest crate, pass
its Cargo manifest relative to the package, such as `--manifest-path ui/Cargo.toml`.
`package` writes a fresh tar archive containing the exact manifest and declared files.
`test` accepts a package directory or archive and compares two fresh guest runs.
Pass `--dependency DIRECTORY` for each additional package used by `package` or `test`.
The embedded base game is available to both commands.

Build a creature that ages in the world and a presentation component that tints resting
animals by following the [example mod walkthrough](modding-examples.md).

## Run with mods

Pass `--mod DIRECTORY` once per external package. Each directory contains its own
`package.toml`. The dedicated server and native client accept the same options for
a fresh game or a save. Substitute the path to your package for `./mods/fox`.

```sh
cargo run -p noumena_client -- --mod ./mods/fox --seed noumena
cargo run -p noumena_client -- --mod ./mods/fox --load colony.nsave
cargo run -p noumena_server -- --mod ./mods/fox --load colony.nsave --dev-console
```

In a development build, rebuild a package component and press **F5** in the client,
or type `reload` followed by Enter in the dedicated server console. The HUD or console
shows the completed tick on success and the reason for a rejection. A package
mismatch clears the view. After correcting the package files, press **F5** to
request a fresh view from the server. Reload preserves the timeline and disabled
systems. A package can migrate its own opaque state. Changing a manifest, definition,
asset, schema, dependency or schedule requires starting or loading a compatible
session. Save after a successful reload to persist the new code fingerprint.
Release binaries reject reload, including builds with optional developer tools.

## Development

Install the pinned tools and run the project's checks:

```sh
proto use
moon run root:setup
moon run :ci
```

For a short headless server run:

```sh
cargo run --locked -p noumena_server -- --ticks 600 --unlimited
```

See [contributing](../CONTRIBUTING.md) for the development workflow and
the [roadmap](roadmap.md) for planned features.

## Release preparation

Prepare a release for review with `noumena-release prepare <version> --no-tag`.
After its commit is merged, `noumena-release tag <version>` fetches
Gitea's main branch, validates the committed manifest/checklist, and
creates an annotated local tag only when HEAD matches. An explicit `--remote`
selects another reviewed source when needed. These commands never push. A preparation
failure may leave local manifest, lockfile or changelog edits for inspection.
Actual publication remains an explicitly authorized release operation.
