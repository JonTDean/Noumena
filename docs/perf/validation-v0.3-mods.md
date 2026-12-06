# v0.3 public mod performance spike

## Reproduce

From the measured checkout, use the pinned workspace toolchain, Python 3 and the installed `wasm32-unknown-unknown` target. The driver builds the host in Cargo’s release profile, builds the public mod CLI, generates independent Rust projects, builds the three guests through the CLI, and builds the shipped base rule crate for WASM through the same CLI. The host uses default Cargo features. The author projects enable the SDK’s `guest` feature; the base crate enables that feature through its wasm32 target dependency. The base build points directly at the repository’s AGPL-with-exception `content/base/rules/Cargo.toml`. The fixture copies base data and assets and excludes the base rules source directory. The four permissive workload author files comprise the shared lifecycle and three guest bodies under `tools/perf/guests`. Use a new work directory for each qualification.

```sh
export CARGO_TARGET_DIR=/home/jdean/.cache/noumena-target
export CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true
export RUST_TEST_THREADS=1 NEXTEST_TEST_THREADS=1 MOON_CONCURRENCY=1
python3 tools/perf/scripts/mod_spike.py --work /tmp/noumena-mod-trial --out /tmp/noumena-mod-trial.json
python3 tools/perf/scripts/mod_budget.py docs/perf/results-v0.3-mods.json
python3 tools/perf/scripts/test_mod_budget.py
```

The output records the clean Git revision, source tree IDs, Cargo lock and compiler, host executable and compiled component SHA-256, build profile and features, guest lockfiles, environment, CPU, kernel and before/after system load. Each row is one fresh process. Individual high-latency observations remain in the file.

## Colony and workload

Every colony uses seed 0 and the shipped empty requested view. A 384×384 habitat holds exactly 20,000 forage plants and 10,000 grazing animals at startup. Capacities are 512 plants and 128 animals per chunk, as in the existing scale fixture. The production package loader and fresh server initialize the shipped ecology rules. The base package in every arm adds one opaque eight-byte pawn-balance schema. The fixture restores 1,000 pawn rows through the normal store admission path, after the last ecology ID, with initial balances 1 through 1,000. The ecology allocator reserves the same IDs in every world.

Three independent server components run every tick in lifecycle order after the base phases.

- Census queries all 1,000 pawns, validates the schema and ordered page in guest memory, sums every balance, and saves the count, frame size, tick and total.
- Herd reads 64 actual grazing animals, decodes their public records and records the sum of IDs and ages.
- Payroll queries the first pawn and submits a real increment to its balance.

After every tick the harness reads each committed guest receipt, the pawn’s stored balance, and the corresponding live herd. It rejects mismatches, diagnostics or a stalled tick. All arms compare the complete initial and final ecology snapshots, including individual plants and animals, config, IDs, view and habitat. The expected payroll updates intentionally distinguish modded and unmodded pawn stores.

## Timing

Each of the four arms runs with native or WASM base policy, with zero or three third-party guests. The native and WASM base use the same repository policy source and package data. Seven independent uninstrumented runs per arm time each complete server update after four warm-up ticks. Twelve measured ticks cover ticks 5–16. Arm order rotates and reverses across repeats. Each paired slowdown is the ratio of the two sums of the twelve raw tick durations. The overhead statistic is the median of seven paired slowdowns. The base backend comparison uses the median total across seven no-mod runs. The timer includes the normal creation and disposal of every guest store/instance, host calls, output, transaction validation, commit, index maintenance and cache changes. Setup measures package admission, component compilation, world generation, population setup and App initialization separately. Data checks sit outside the tick timer.

Three additional instrumented replays per arm capture individual transfer measurements. The host samples its monotonic clock inside the first context import. The guest receives that reply, issues the real query, receives the wire frame, validates it and sums its payloads. The second context import stops the clock. The first import’s return and the second import’s entry are inside the interval. Clock values never reach the guest. The host-response subinterval ends after the adapter constructs its return batch. The invocation timer includes fresh store setup/instantiation, guest work, lowering, publication and store disposal, up to the host observation before transaction validation/commit. The setup prefix ends after successful instantiation and before the guest export. The full tick measures the remainder.

The gate uses nearest-rank p95 over 36 warmed 1,000-row round trips per base backend. Each frame has 20,016 bytes, with 16 header bytes and 1,000 records of 8-byte ID, 4-byte length and 8-byte balance. Invocation traffic also charges context calls, query arguments, state and publication. The first tick of each instrumented run records the cold page separately. One session-wide derived cache retains up to 64 KiB of frame bytes and at most 4,096 ID/offset pairs. A same-width committed overwrite patches its bytes. Inserts, removals and width changes affecting the page invalidate it. Transactions with staged commands bypass the cache. Every call still transfers the frame into the fresh guest.

## Release-candidate measurements

The game 0.3.0 release candidate used source `4f68202f121060d86da0dd3d3ae4ed28b3017301` (`rustc 1.100.1`, `Wasmtime 51.0.1`, Debian Linux 6.12.111, Intel Core i9-7980XE) and the public authoring tool to rebuild all four components. Forty fresh processes produced 480 measured ticks across paired native and WASM base runs. One-minute load was 15.71 at the start and 13.60 at the end; available RAM was approximately 5.19 GiB (`5,440,524 kB`) with 104 kB free swap at the start (`5,251,500 kB` available RAM and 104 kB free swap at the end).

| Base backend | Median control tick | Median three-mod tick | Median paired overhead | Warm query p95 | Warm maximum | First query, cold |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Native | 18.116 ms | 18.854 ms | +4.792% | 29.806 µs | 34.505 µs | 85.925–93.778 µs |
| WASM | 24.554 ms | 25.038 ms | +2.006% | 26.604 µs | 29.650 µs | 96.531–97.871 µs |

Native control used 26.22% less elapsed time than WASM control. All 14 paired slowdowns stayed below 20% (`-3.578%` to `+11.766%` native; `-0.445%` to `+3.980%` WASM). Both backends passed the median overhead limit of 20% and the warm p95 limit of 50 µs. Of 72 individual warmed measurements, 0 exceeded 50 µs. The six cold first-page measurements ranged from 85.925 to 97.871 µs. Every run retained 1,000 pawns, 10,000 animals and 20,000 plants and matched ecology digests `4081d6f1f09fac94` -> `d5ce973e48f5ad35`. Native remains the shipped base backend. The raw artifact records each fresh process, its measurements and the hashes of each component, the author CLI, host, cargo locks and base data. Its SHA-256 is `040b9a58912f258fa5800f6fd9a42f9b5ca11c27c8b6e82807b9665be8ab66fb`. [Release-candidate samples](results-v0.3-mods.json)

## Pre-version measurements

Source `142226a36cd310d0e9a6b6afcfaeb3bb02d0d039` used rustc 1.100.1 and Wasmtime 51.0.1 on Debian Linux 6.12.111, Intel Core i9-7980XE. One-minute load was 18.82 at the start and 16.92 at the end. The workstation had approximately 3.4 GiB available RAM and 32 KiB free swap at the start.

| Base backend | Median control tick | Median three-mod tick | Median paired overhead | Warm query p95 | Warm maximum | First query, cold |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Native | 18.527 ms | 19.089 ms | 3.15% | 31.894 µs | 41.307 µs | 91.352–107.069 µs |
| WASM | 25.378 ms | 25.722 ms | 1.76% | 29.982 µs | 32.506 µs | 98.963–111.375 µs |

All 14 paired slowdowns stayed below 20%. Native-base pairs ranged from +1.62% to +4.60%, and WASM-base pairs ranged from +0.52% to +5.29%. Both warmed p95 values passed the 50 µs budget. All 72 individual warm queries completed within 50 µs. All six cold first-page queries exceeded 50 µs.

The median census invocation, including fresh-instance setup, took 143.077 µs with native base and 128.128 µs with WASM base. The median time through host response construction was 6.853 and 5.853 µs. The median sum of instance setup prefixes per modded tick was 179.544 µs across six guest invocations with native base and 308.408 µs across ten with WASM base. Fresh colony setup medians were 759 and 1,097 ms for native control and modded worlds, and 1,411 and 1,741 ms for WASM.

Every run started at ecology digest `4081d6f1f09fac94`, ended at `d5ce973e48f5ad35`, and retained all three populations. At tick 16 census saved 500,515, herd saved 1,350,485, and payroll left the first pawn’s balance at 17. Each warm census invocation used 88,721 fuel and 1,179,648 bytes of linear memory and charged 20,225 bytes across four host calls. Native query inspection ranged from 30,870 to 33,450 index entries and committed records per tick. The sparse regression covers empty and one-record deadline and chunk selections at a maximum of two inspections out of 1,024 records. Broad unfiltered reads still inspect their records.

The raw file includes all 480 measured tick durations from 40 processes, with instrumented observations clearly marked. [Pre-version samples](v0.3/mods-post-review-qualification.json) · [Backend decision](../adr/0012-base-rule-backend.md)

Two earlier 40-process qualifications retain their original bytes and pass the current validator. At `4e99fb2`, warm p95 was 28.130 and 24.019 µs with zero warm exceedances. At `969df28`, warm p95 was 29.688 and 27.574 µs. One WASM-base warm observation reached 91.277 µs, including a 75.209 µs host-response prefix. The complete SDK record header still takes the fast path in the current run, and truncated input now preserves the public fault-code order. All four rebuilt components, the benchmark host and CLI have different hashes from the pre-review run. The guest and workspace lockfiles and both copies of the base data match across the runs. [First qualification](v0.3/mods-first-qualification.json) · [Pre-review qualification](v0.3/mods-pre-review-qualification.json)

The pre-version measurements above qualify their recorded revisions. The release-candidate measurements use the 0.3.0 source. Hosted acceptance and publication remain pending.
