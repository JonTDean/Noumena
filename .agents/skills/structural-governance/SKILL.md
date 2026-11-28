---
name: structural-governance
description: Audit and refactor first-party source trees to enforce per-directory child and file limits plus a non-comment source-line limit. Use when structural limits require cohesive module extraction, renaming, relocation, automated enforcement, and behavior-preserving verification; do not use for ordinary feature work with no structural-governance request.
---

# Structural Governance

Enforce source-tree limits as architectural constraints, not as a file-shuffling exercise.

## Default Policy

Unless the user explicitly supplies different values, require every governed directory to have:

- Zero to three direct governed child directories, inclusive.
- One to four direct source files, inclusive.
- No source file above 200 source lines of code (SLOC).

Exclude blank and comment-only lines from SLOC. Count a line containing code and a trailing comment once. Handle block comments, documentation comments, strings containing comment markers, and each governed language accurately; do not use a line-prefix approximation when it can miscount them.

Treat the requested thresholds as fixed acceptance criteria during a run. Do not raise them to make failures disappear.

## Establish the Boundary

Begin with a read-only inventory of repository instructions, workspace manifests, tracked files, language conventions, test runners, and working-tree changes.

Define and report the governed roots before editing. Include all hand-authored first-party application, package, tool, test, and test-helper source within those roots, including the governance implementation itself. Discover source types from the repository rather than assuming a single language.

Exclude only material that is not first-party source: repository metadata, dependency trees, caches, compiler or bundler output, coverage output, binary assets, data-only fixtures, and demonstrably generated files. A generated file is outside the boundary only when its provenance is explicit. These are boundary classifications, not exceptions.

Once a path is inside a governed root, do not add path allowlists, suppressions, grandfathered files, skipped subtrees, or special filename exemptions. Count direct source files and direct child directories participating in that governed tree.

If the requested meaning of `file`, `directory`, or `LOC` differs from this policy, preserve the user's definition and record it in the automated test.

## Add Executable Enforcement

Implement the check in the repository's existing test or task system and make the normal CI path execute it. Prefer existing dependencies; add a dependency only when accurate language-aware SLOC measurement cannot otherwise be achieved.

The check must:

- Traverse every governed root recursively.
- Apply minimum and maximum values inclusively.
- Produce stable, path-sorted diagnostics with the measured value and expected range.
- Report all violations in one run rather than stopping at the first.
- Resolve paths independently of the caller's working directory.
- Fail closed when a configured governed root is missing or cannot be inspected.
- Test its own boundary, counting, traversal, and diagnostic behavior.

Cover representative comment syntax for every governed language. Include boundary cases at 1 and 4 files, 3 child directories, and 200 SLOC, plus failures immediately outside each limit.

## Restructure by Ownership

Use the violation report as the inventory, then repair the smallest coherent architectural slices. Preserve behavior, public contracts, storage semantics, and test expectations.

- Split modules by domain responsibility or architectural layer, not at arbitrary line numbers.
- Move misplaced behavior to the domain or layer that owns it.
- Follow the dominant language and package naming convention. Normalize inconsistent names in the affected module when needed.
- Replace vague buckets such as `utils`, `helpers`, `common`, `misc`, or numbered overflow directories with responsibility-revealing names.
- Use `mod.rs`, `__init__.py`, or `index.ts` only as meaningful module declarations or public export façades. They count as source files and must satisfy the same limits.
- Preserve stable import paths with deliberate re-exports when useful, but do not retain empty compatibility layers that defeat the structure.
- When a directory has too many child directories, introduce no more than three cohesive domain or layer groupings and relocate children beneath them.
- When a directory has no direct source file, consolidate it or add a meaningful ownership or export module; never add filler.
- Update imports, exports, module declarations, manifests, mocks, fixtures that reference code paths, and tests as one atomic move.

Do not duplicate code, compress readable code, delete documentation comments, combine unrelated responsibilities, or create artificial nesting merely to satisfy a counter.

## Work Safely

Before mutations, state the governed boundary, anticipated path-level scope, and naming or placement decisions. If the user requested an approval checkpoint, stop there until they approve.

Preserve unrelated working-tree changes. Make structural changes in reviewable, coherent tranches and rerun the governance check plus the affected language tests after each tranche. Use the repository's supported Moon tasks for final formatting, linting, type checking, tests, integration tests, builds, and contract drift checks as appropriate to the changed scope.

Do not change generated contracts directly. Regenerate them only when the refactor legitimately changes their source contract.

## Completion Evidence

Finish only when:

- The governance check reports every governed root compliant with no source exceptions.
- Relevant native tests and repository-level verification pass.
- Public entry points and generated-contract drift remain correct.
- The final report identifies governed roots, renamed or relocated modules, verification commands, and any unrelated pre-existing failures without conflating them with this work.
