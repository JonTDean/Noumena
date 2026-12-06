# 0012 — Run the shipped base rules natively through the public mod API

- **Status** Accepted for the v0.3 implementation worktree
- **Date** 2026-12-05

## Context

The base ecology policy can run as trusted Rust or as a compiled WebAssembly component. Both builds use the same rule source, public batched host API, package definitions and scheduling model. Third-party simulation packages require sandboxed components.

## Decision

Choose the native build of the shipped base rules by default. A declared base server component selects the WASM backend. Dependency and system replacement resolution still runs before scheduling on both backends.

The median unmodded tick took 18.866 ms natively and 25.532 ms as WASM. Native base used 26.1% less elapsed time on the same colony. Both backends advanced to the same ecology digest. Three guest mods added 1.32% median paired overhead to native base and 0.87% to WASM base. The warmed 1,000-record query p95 was 29.688 µs and 27.574 µs respectively. One warmed WASM-base query took 91.277 µs. The six cold first-page queries took 86.524–140.275 µs.

## Consequences

Keep both backend paths covered by equivalence and replacement tests. The production replacement scenario suppresses the selected original phase and exercises the remaining base phase. External guests keep their fresh-instance sandbox and deterministic limits. Native base execution avoids its own per-invocation store and instance setup. The measured scope is a fresh ambient colony through tick 16. Longer runs, other hardware and other mod workloads can produce different ratios.

The complete workload, raw evidence, source and measurement boundaries accompany this decision. [Performance report](../perf/validation-v0.3-mods.md) · [Raw samples](../perf/results-v0.3-mods.json)
