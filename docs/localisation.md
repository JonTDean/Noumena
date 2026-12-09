<!-- SPDX-FileCopyrightText: 2026 Noumena contributors -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Localisation Guide

Noumena ships with a zero-dependency, compile-time localisation framework in `crates/noumena_client/src/menu/settings/i18n/` with deterministic `en-US` fallback.

## Bundled Locales (v0.10)

| Code | Language | Module |
|---|---|---|
| `en-US` | English (US) — baseline | `i18n/en.rs` |
| `es-ES` | Español (ES) | `i18n/es.rs` |
| `fr-FR` | Français (FR) | `i18n/fr_de.rs` |
| `de-DE` | Deutsch (DE) | `i18n/fr_de.rs` |

Players switch locales live in **Settings → Display → Accessibility & Language → Language**; the selected `locale` persists in `settings.json`.

## Adding a New Locale

1. Add a variant to `LocaleId` in `crates/noumena_client/src/menu/settings/i18n/mod.rs` and include it in `LocaleId::ALL`, `code()`, `label()`, and `next()`.
2. Provide translations for every key in `en::CORE_KEYS`.
3. Run `cargo nextest run -p noumena_client i18n` — the test suite verifies that every bundled locale translates every core key and falls back deterministically to `en-US` for unknown keys.

## Mod-Contributed Translation Keys

Mods declare namespaced UI labels (`my.mod:panel.title`). When a locale does not override a mod key, `LocaleId::t` falls back to `en-US` and then returns the key verbatim so UI controls never render blank.
