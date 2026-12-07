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
| Plant plan | 16 | 2,603,976 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Animal plan | 6 | 736,249 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Plant run | 91 | 11,884,752 | 79,245 | 89,989 | 0 | 0 | 0 | 0 | 0 |
| Animal run | 179 | 7,696,329 | 19,119 | 0 | 5,477 | 24,994 | 11,307,648 | 438,016 | 64,919,040 |

All counters above were identical across backends. Transfer includes canonical
inputs and results. Charged nodes include the logical work of route hits. Peak
map and held map bytes are logical charges for navigation construction and the
invocation's admitted map set.

| Invocation | Native elapsed | Native host bytes / allocations | Wasm elapsed | Wasm host bytes / allocations | Guest linear bytes | Guest fuel |
|---|---:|---:|---:|---:|---:|---:|
| Plant plan | 33.29 ms | 9,800,255 / 50,103 | 29.60 ms | 9,810,019 / 50,099 | 1,441,792 | 81,764,891 |
| Animal plan | 7.25 ms | 2,383,722 / 10,127 | 6.92 ms | 2,373,134 / 10,049 | 1,507,328 | 15,549,514 |
| Plant run | 388.88 ms | 88,257,858 / 450,783 | 395.48 ms | 78,725,635 / 450,069 | 20,119,552 | 841,755,792 |
| Animal run | 5.84 s | 147,262,749 / 263,370 | 5.48 s | 125,073,380 / 219,617 | 19,988,480 | 636,806,827 |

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
| Plant plan | 4 | 172,424 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Animal plan | 4 | 91,537 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Plant run | 13 | 1,180,819 | 3,304 | 27,852 | 0 | 0 | 0 | 0 | 0 |
| Animal run | 157 | 6,075,865 | 1,685 | 0 | 522 | 1,854 | 8,394,432 | 438,016 | 48,167,872 |

| Invocation | Native elapsed | Native host bytes / allocations | Wasm elapsed | Wasm host bytes / allocations | Guest linear bytes | Guest fuel |
|---|---:|---:|---:|---:|---:|---:|
| Plant plan | 9.55 ms | 623,551 / 3,321 | 9.13 ms | 637,347 / 3,343 | 1,376,256 | 4,636,730 |
| Animal plan | 3.04 ms | 284,360 / 1,278 | 3.37 ms | 277,948 / 1,211 | 1,310,720 | 3,566,871 |
| Plant run | 262.82 ms | 7,215,378 / 35,875 | 256.02 ms | 6,720,151 / 35,793 | 2,424,832 | 54,155,884 |
| Animal run | 4.82 s | 76,206,961 / 134,084 | 4.85 s | 68,845,037 / 114,777 | 14,352,384 | 348,310,141 |

## Fuel calibration

At the original 10,000,000 fuel, both plans exhausted the store. At the initial
179-call batching stage grazer execution consumed 1.39 billion fuel. Streaming
plant planning, chunk-indexed occupancy and cached deadline phases reduced the
plant peak from 1.52 billion. Batched routes and ordered short-radius food
lookups with full-radius fallback reduced grazer demand to 636,806,827.

All packages receive 1,073,741,824 fuel per invocation. The busiest measured
phase used 841,755,792, leaving 231,986,032 fuel (27.56% of observed demand).
The synchronized fixture runs at the production limit. An independent
diagnostic repeats it at ten billion to measure the whole workload when tuning.
Every host work limit and the aggregate 64 MiB guest memory cap apply to both.
The deterministic infinite-loop regression exercises the default twice and a
separate epoch interruption. Production runtime ownership of a periodic epoch
ticker is an integration requirement for Task 9.

## Reproduction

The measured native host, component source, package data, test fixtures and
limits are at `89260acffd91057280825d7f354556d819e66bbf`. This run includes
species-bound component selection, grazer profile validation and host-owned
refusal and diagnostic reporting. The previous qualification at `939c4dd`
consumed 841,156,000 fuel in the busiest phase and is archived in the history
of this report at `b4faac2`.

Use Rust 1.100.1 (20ddd0171) with the `wasm32-unknown-unknown` target installed. Run
`CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 RUST_TEST_THREADS=1 cargo test --locked --offline -p noumena_sim --test budgets -- --include-ignored --nocapture`.
The harness builds the actual package, encodes its WIT component, instantiates
it and writes the component beside the core module under
`wasm32-unknown-unknown/release` in Cargo's target directory. All three qualification tests passed in 313.06 seconds.
The captured qualification log has SHA-256
`e96569777356e17f3f51a30addf9acf9b5bf8925645b656b2a79ea337906f733`.

| Release artifact | Bytes | SHA-256 |
|---|---:|---|
| noumena_base_rules.wasm | 308,803 | `ea4a907e121f9077f6b6dad0324de54d937131c2a184500d2ea1eddde2f16751` |
| noumena_base_rules.component.wasm | 308,516 | `d2d65d9419839dd4eda72c6bd94e00712e11fe6e7d549659a3e768e81eeecff6` |
