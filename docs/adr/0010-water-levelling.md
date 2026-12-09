# ADR 0010: Defer connected-body water levelling

- Status: accepted for v0.1 by the owner on 2026-11-29

## Decision

Keep the deterministic integer water planner for v0.1 and carry its limitations into v0.2.
Water still falls, conserves volume in closed systems, crosses chunk boundaries, and flows off-screen.
Flat-ground flooding is limited: one-unit depth differences do not trigger sideways transfers, so a
staircase can settle instead of levelling across an entire connected body. Exact symmetry adds another
limitation: a two- or three-unit puddle surrounded by four equally dry neighbours cannot spread.
These are accepted gameplay limitations, pinned by the staircase and small-puddle tests in
`crates/noumena_liquid/tests/flow.rs`.

## Why

Whole-unit transfers at a difference of one can oscillate under a naive local rule. This does not
prove all local rules oscillate: deterministic tie-breaking or additional state can avoid that with
other trade-offs. Deferral is a scope decision, not an impossibility claim. Keeping the current rule
lets world persistence and the first ecology systems use one known, tested water model.

## Follow-up: connected-body levelling (milestone unassigned)

Implement stable levelling across connected bodies, including large flat caverns, without requiring
pressure or magma. Evaluate a body-level solver against deterministic local tie-breaking with state.
Acceptance must cover volume conservation, repeatable hashes, save/load continuation, chunk-border
independence, symmetry trade-offs, bounded work per tick, and convergence of two- and three-unit
puddles. Add performance scenarios before selecting the solver. Pressure and magma remain separate
future work; neither is a prerequisite for investigating levelling.

## Planning assignment — 2026-12-09

The owner assigned connected-body levelling and full water engineering to
[v0.12](../versions/v0.12.md), with boat/canal transport in [v0.14](../versions/v0.14.md).
This assigns future work; it does not change the historical v0.1 acceptance or claim the solver is implemented.
See the [shared contract](../design/expansion/contracts.md) and version dossiers for topology,
conservation, persistence and convergence requirements.
