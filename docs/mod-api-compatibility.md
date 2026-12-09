<!-- SPDX-FileCopyrightText: 2026 Noumena contributors -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Mod API Compatibility Policy (`1.0.0-rc.1`)

Starting with **v0.10 — Stabilisation**, Noumena freezes the public Mod API at **`1.0.0-rc.1`** (`api = { major = 1, minor = 0 }`).

## SemVer Compatibility Guarantees

1. **Major Version (`1.x`):**
   - No breaking removals or incompatible changes to existing WIT interfaces (`wit/api/`), tick phase ordering (`Phase::ALL`), host ABI calls, or binary record layouts (`PW01`, `BP01`, `IS01`, `ZN01`, `EV01`, `NW01`, `NF01`, and `schema::settlement`).
   - All mods built against `api = { major = 1, minor = 0 }` load and run unchanged on every `1.x` host.
2. **Minor Versions (`1.1`, `1.2`, …):**
   - Strictly additive: new optional events, component definitions, UI extension surfaces, or query helpers.
   - Hosts running `1.N` admit any mod declaring `1.0..=1.N`.
3. **Transition Window (`0.1..=0.7`):**
   - During the `1.0.0-rc.1` release candidate cycle, `noumena_mod_host` continues admitting existing `0.1..=0.7` packages so sample mods and beta packs remain testable while migrating manifests to `api = { major = 1, minor = 0 }`.
   - Unsupported versions (`0.0`, `0.8+`, `1.1+`, `2.0+`) are rejected cleanly at admission time.

## Package `state_schema` & Save Migration

- Each package declares a positive integer `state_schema` in `package.toml`.
- When a mod increments `state_schema`, the host invokes `Rule::migrate(host, from_schema, to_schema, old_state)` atomically at load time before tick execution resumes.
- Save Format `8` is frozen for v0.10 → v1.0; saves made in v0.10 load in v1.0 with identical world state hashes.

## Deprecation Policy

- No public symbol or WIT function is removed within major version `1`.
- Any superseded interface is marked deprecated in release notes for at least two minor releases and retained until `2.0`.


## Expansion planning addendum — 2026-12-09

The owner has inserted planned gameplay milestones v0.11–v0.15 before v1.0. The
[shared compatibility contract](design/expansion/contracts.md) requires preservation of existing
API 1.0 reads **and writes**, with additive capabilities and transactional adapters where canonical
state changes. This documentation does not change admitted package ranges or runtime versions.

The historical freeze above describes the v0.10 baseline. Future component layouts must carry schema
migrations even when stored inside the same Save v8 container. Any necessary container or protocol
change requires explicit compatibility evidence and its own version change; game numbering does not
choose those numbers. Migration preserves semantic state; hash identity across changed rule versions
must not be claimed in place of deterministic continuation within the same qualified version.
