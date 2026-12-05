# Base ecology host measurements

On 2026-12-05 the simulation ran the shipped base Rust rule both natively and as
a release `wasm32-unknown-unknown` component under Wasmtime 51.0.1. The fixture
seeded 50,000 plants and 10,000 grazers on a 384×384 habitat, seed 0, with
capacities of 512 plants and 128 animals per chunk. Both backends used the
same public host and the same package data. Each replay began with cold caches.

## Synchronized transition

Setting the completed clock to 63 immediately after founding made all 60,000
records due together on tick 64. Every surviving record accounted through 64
and received a later deadline. Native and Wasm produced the same world hash.

| Invocation | Calls | Transfer bytes | Commands | Spatial visits | Searches | Charged nodes | Domain tiles | Peak map bytes | Peak held map bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Plant plan | 16 | 2,603,972 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Animal plan | 6 | 736,245 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Plant run | 91 | 11,884,744 | 79,245 | 89,989 | 0 | 0 | 0 | 0 | 0 |
| Animal run | 179 | 7,696,321 | 19,119 | 0 | 5,477 | 24,994 | 11,307,648 | 438,016 | 64,919,040 |

All counters above were identical across backends. Transfer includes canonical
inputs and results. Charged nodes include the logical work of route hits. Peak
map and held map bytes are logical charges for navigation construction and the
invocation's admitted map set.

| Invocation | Native elapsed | Native host bytes / allocations | Wasm elapsed | Wasm host bytes / allocations | Guest linear bytes | Guest fuel |
|---|---:|---:|---:|---:|---:|---:|
| Plant plan | 35.94 ms | 9,800,143 / 50,101 | 29.58 ms | 9,809,451 / 50,099 | 1,441,792 | 81,463,683 |
| Animal plan | 7.34 ms | 2,383,610 / 10,125 | 6.90 ms | 2,372,566 / 10,049 | 1,507,328 | 15,488,318 |
| Plant run | 390.34 ms | 88,257,742 / 450,781 | 396.60 ms | 78,725,063 / 450,069 | 20,119,552 | 841,156,000 |
| Animal run | 5.34 s | 147,262,633 / 263,368 | 5.55 s | 125,072,808 / 219,617 | 19,988,480 | 636,210,633 |

The allocator probe observed the single-process, single-test-thread host between
transaction begin and rule return, before final validation and commit. Host
bytes are cumulative allocation requests measured by `stats_alloc`, including
positive realloc growth. Allocation counts exclude realloc calls. Peak live heap
and process RSS were outside this measurement. Guest linear bytes come from the store-wide
memory limiter. Consumed guest fuel comes from the store after return.
Elapsed times include host queries and Wasmtime calls. The longest invocation
performed 5,477 searches with a cold navigation cache. These single observations
use the optimized test host with debug information on the i9-7980XE reference
workstation, Linux 6.12.111+deb13-amd64. The release performance acceptance
uses its own warmup, sampling and end-to-end tick budgets.

## Original 1,088-tick window

From the founding tick, both fresh worlds advanced the same requested camera at
(2455, 2063), level 45, default zoom and reference viewport from tick 1 through
1,088. Both finished with 86,726 plants and 17,590 grazers and identical world
hashes. All 4,352 paired invocations matched on calls, bytes, commands, spatial
visits, searches/nodes and all three navigation map counters. The tables
report the maximum of each counter across the 1,088
invocations of its phase. Different columns can peak on different ticks.

| Invocation | Calls | Transfer bytes | Commands | Spatial visits | Searches | Charged nodes | Domain tiles | Peak map bytes | Peak held map bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Plant plan | 4 | 172,420 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Animal plan | 4 | 91,533 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Plant run | 13 | 1,180,811 | 3,304 | 27,852 | 0 | 0 | 0 | 0 | 0 |
| Animal run | 157 | 6,075,857 | 1,685 | 0 | 522 | 1,854 | 8,394,432 | 438,016 | 48,167,872 |

| Invocation | Native elapsed | Native host bytes / allocations | Wasm elapsed | Wasm host bytes / allocations | Guest linear bytes | Guest fuel |
|---|---:|---:|---:|---:|---:|---:|
| Plant plan | 8.30 ms | 623,439 / 3,319 | 12.43 ms | 636,779 / 3,343 | 1,376,256 | 4,615,716 |
| Animal plan | 3.10 ms | 284,248 / 1,276 | 2.81 ms | 277,380 / 1,211 | 1,310,720 | 3,558,873 |
| Plant run | 246.95 ms | 7,215,262 / 35,873 | 262.49 ms | 6,719,579 / 35,793 | 2,424,832 | 54,051,552 |
| Animal run | 4.47 s | 76,206,845 / 134,082 | 4.92 s | 68,844,465 / 114,777 | 14,352,384 | 347,676,300 |

## Fuel calibration

At the original 10,000,000 fuel, both plans exhausted the store. At the initial
179-call batching stage grazer execution consumed 1.39 billion fuel. Streaming
plant planning, chunk-indexed occupancy and cached deadline phases reduced the
plant peak from 1.52 billion. Batched routes and ordered short-radius food
lookups with full-radius fallback reduced grazer demand to 636,210,633.

All packages receive 1,073,741,824 fuel per invocation. The busiest measured
phase used 841,156,000, leaving 232,585,824 fuel (27.65% of observed demand).
The synchronized fixture runs at the production limit. An independent
diagnostic repeats it at ten billion to measure the whole workload when tuning.
Every host work limit and the aggregate 64 MiB guest memory cap apply to both.
The deterministic infinite-loop regression exercises the default twice and a
separate epoch interruption. Production runtime ownership of a periodic epoch
ticker is an integration requirement for Task 9.

## Reproduction

The measurement sources, including the native host, compiled guest source,
budget harness, package and limits, are recorded at
`939c4dd3dbd9a894266290a5d4090dfb8f02fc25`. The qualified source at
`491624493bc314e83f9ab7f8b183f65b24ce545d` subsequently made the spatial
visitor's error type explicit, simplified a reference coercion and probe
imports, moved the sim's test-only rule dependency and extended equivalence
fixtures. A final-source synchronized rerun reproduced both the component hash
and every phase's fuel, memory and charged-work totals. All 15 path integration
tests passed on that source.

Use Rust 1.100.1 (20ddd0171) with the `wasm32-unknown-unknown` target installed. Run
`RUST_TEST_THREADS=1 cargo test --locked --offline -p noumena_sim --test budgets -- --include-ignored --nocapture`.
The harness builds the actual package, encodes its WIT component, instantiates
it and writes the component beside the core module under
`wasm32-unknown-unknown/release` in Cargo's target directory. All three qualification tests passed in 312 seconds.
The captured qualification log has SHA-256
`2dca7c9f0157f1ab79af076002a5ccb04996f2874eacc5faa2dd97c823fba6bb`.

| Release artifact | Bytes | SHA-256 |
|---|---:|---|
| noumena_base_rules.wasm | 305,058 | `06cd363c0282a8e78a1ed8fa70ef89ad4ef19c1deeaed05f32f6244eaa78dc2d` |
| noumena_base_rules.component.wasm | 304,436 | `110bac9026bdb5a07394c927e6d8c037f08e2912e88e77d2daf2de598a70144e` |
