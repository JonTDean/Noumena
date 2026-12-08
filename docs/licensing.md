# Licensing, in plain language

This page explains Noumena's licences. The licence texts in [`LICENSES/`](../LICENSES) and
[`LICENSE-EXCEPTION.md`](../LICENSE-EXCEPTION.md) are what legally apply; this page is a guide.
`REUSE.toml` records which licence covers which path.

| What | Licence |
|---|---|
| Game and tool code | GNU AGPL-3.0-or-later, with the Noumena Mod Exception |
| Base-game content (`content/**`: art, audio, text, data definitions) | CC-BY-SA-4.0 |
| Base-game rules code (`content/base/rules/**`, from v0.3) | GNU AGPL-3.0-or-later, with the Noumena Mod Exception |
| Documentation (`docs/**`) | CC-BY-SA-4.0 |
| Mod SDK crate, WIT interface files, Rust project template and author examples (including `content/examples/**` and `tools/perf/guests/*.rs`) | MIT OR Apache-2.0 |

The Noumena Mod Exception is a draft. It must be reviewed by a qualified lawyer before Noumena 1.0.

## For contributors

- Your code contributions are licensed under AGPL-3.0-or-later with the Mod Exception, and your content
  and documentation contributions under CC-BY-SA-4.0.
- Sign off every commit (`git commit -s`) to certify the Developer Certificate of Origin. There is no CLA.
- "Or later" lets the project adopt a future version of the AGPL without asking every contributor.
- New dependencies must use a licence compatible with the AGPL. `moon run root:deny` checks this.

## For mod authors

- A mod that interacts with Noumena **only through the published mod interfaces** (the WIT definitions,
  the data-package formats and the mod SDK) is not covered by the AGPL. You may license it however you
  like, including proprietary licences, and you may sell it.
- The mod SDK and generated template are MIT OR Apache-2.0, so building against it never brings AGPL obligations into your mod.
- If your mod **bundles or modifies base-game assets**, those assets stay under CC-BY-SA-4.0: credit them
  and share your changes to them under the same licence. Assets you make yourself are yours to license.
- If your mod copies or modifies Noumena's own code (other than the SDK), that part is under the AGPL.

## For server hosts

- You may run Noumena servers, including commercially.
- If you run a **modified** server, the AGPL requires you to offer its complete source code to the
  players who connect to it. From v0.7 the server's handshake advertises a source-code URL, and clients
  show it, so this is easy to comply with.
- Running unmodified official releases needs nothing extra: the official source is already public.
