# 0007 — Licensing: AGPL code with a mod exception, CC-BY-SA content

- **Status:** Accepted
- **Date:** 2026-11-28

## Context

Noumena is free and open source, its servers are self-hosted, and mod authors must be free to license
and sell their mods.

## Decision

- Code: **AGPL-3.0-or-later** with the **Noumena Mod Exception** (an additional permission under AGPL
  §7): works that use only the published mod interfaces may use any licence, including commercial.
- Base-game content and documentation: **CC-BY-SA-4.0**.
- Mod SDK and WIT files (from v0.3): **MIT OR Apache-2.0**.
- Contributions: the **Developer Certificate of Origin** (`git commit -s`), with no CLA.
- Bookkeeping: **REUSE** (`REUSE.toml`, `LICENSES/`), checked in CI; dependency licences checked by
  cargo-deny.

## Alternatives considered

- **AGPL-3.0-only** — keeps the licence fixed, but without a CLA moving to a future AGPL would need
  every contributor's consent. "Or later" avoids that.
- **A CLA** — allows relicensing, but deters contributors.
- **AGPL for assets** — fits code, but is awkward for art and audio.

## Consequences

- Anyone running a modified server must offer its source to players; the v0.6 handshake makes this easy.
- Mods that bundle or modify base-game assets are bound by CC-BY-SA for those assets.
- The exception text is a draft and must be reviewed by a qualified lawyer before v1.0.
