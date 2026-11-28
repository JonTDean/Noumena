# vX.Y — Theme name

Copy this file to `vX.Y.md`. Keep every heading: `moon run root:docs-check` and the release gate
read them. Change a version's scope only through a pull request to its doc.

## Status

One of: planned, in progress, or released (with the date).

## Theme

One paragraph: what this version is for, and which pillars it advances — scale, fast loading,
modding, one world plus more worlds, or multiplayer.

## In scope

What this version builds.

## Out of scope

What it deliberately leaves for later, and which version picks it up.

## Deliverables

The concrete things that exist when it's done: crates, tools, documents, assets.

## Acceptance criteria

Each criterion is testable and names the test, benchmark or demo that proves it.

## Performance budgets

Numbers measured on the [reference machine](../perf/reference-hardware.md). Each one is also a
`[[budget]]` in [`docs/perf/budgets.toml`](../perf/budgets.toml).

## Version changes

The game, mod API, save-format and protocol versions this release sets, as defined in
[`docs/versioning.md`](../versioning.md).

## New crates

Crates this version adds, with one line each on what they own.

## Risks and open questions

What could go wrong or is still undecided, and how this version will find out.

## Exit checklist

Tick boxes. The release gate refuses to tag `vX.Y.0` until every box is ticked.

- [ ] Every acceptance criterion passes
- [ ] Every performance budget is met on the reference machine, with results committed to `docs/perf/`
- [ ] Status above is set to "released" with the date
