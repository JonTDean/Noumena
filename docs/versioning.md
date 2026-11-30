# Versioning

Noumena has four independent version numbers. Each changes for its own reasons, and each is checked
where it matters.

| Version | Form | Where it lives | From | Checked when |
|---|---|---|---|---|
| Game | SemVer (`0.1.3`) | `[workspace.package].version` in `Cargo.toml` | v0.0 | Tagging and releasing |
| Mod API | SemVer, as a WIT package version (`noumena:api@0.1.0`) | the WIT package in `noumena_mod_sdk` | v0.3 | Loading a mod: its declared API range must include the game's |
| Save format | Integer (`SAVE_FORMAT_VERSION`) | `noumena_save` | v0.1 | Loading a save: older versions migrate, newer ones are refused clearly |
| Network protocol | Integer (`PROTOCOL_VERSION`) | `noumena_net` | v0.6 | Connecting: client and server must support each other's version |

## Game version

- All workspace crates inherit the exact `[workspace.package].version` until 1.0.
  The release tag must be `v` followed by that full version, including any prerelease or build
  suffix. Client/server binaries and the client HUD report that package version; a mismatch fails
  the release gate.
  Container tags alone encode `+` as `_`, because OCI tags exclude `+` and SemVer excludes `_`;
  release evidence records both spellings. Git tags, archive names and binaries keep the full version.
- Before 1.0, each **minor** version is a roadmap milestone (`0.1.0`, `0.2.0`, …), and **patch**
  versions are fixes within it.
- Prepare a reviewable release commit with `moon run root:release -- X.Y.Z --no-tag`. It bumps
  the workspace and lockfile versions and regenerates `CHANGELOG.md`, without creating a tag.
  An incomplete exit checklist does not prevent preparing this commit; it still prevents tagging.
- After the release commit is merged and its checks and exit checklist pass, run
  `cargo run --locked -p noumena_release -- tag X.Y.Z --remote gitea` from the clean matching
  Gitea `main` commit. It checks the committed package version and creates one annotated local tag.
  Pushing that specific tag is the separate publication step.
- The legacy `prepare` command without `--no-tag` also creates a local tag and therefore requires
  the completed release checklist before changing files.
- The release gate requires `docs/versions/vX.Y.md` for every tag, and a fully ticked exit checklist
  for every tag that isn't a pre-release.

### Pre-release labels

| Label | Meaning |
|---|---|
| `-alpha.N` | A playtest build; the milestone is incomplete. |
| `-beta.N` | Feature-complete for its milestone; fixing and tuning. |
| `-rc.N` | A release candidate; only blocking fixes. |

Pre-releases skip the exit-checklist check, so a milestone's artifacts can be published and verified
(for example `v0.0.1-alpha.1`) before its checklist is complete.

## Mod API version

- Bumped by the mod API's own changes, not the game's. Before 1.0 a minor bump may break mods; from
  1.0 the compatibility policy applies (published with v1.0).
- Mods declare the API range they support in their package manifest.

## Save format version

- Bumped whenever the saved layout changes. Every bump ships a migration from the previous version, so
  older saves keep loading; a save from a newer version is refused with a clear message.
- Snapshot tests pin the save header, and a fuzz target exercises save loading.

## Network protocol version

- Bumped whenever messages change incompatibly. Client and server exchange versions in the handshake,
  and a mismatch is refused with a clear message before any game state is sent.
