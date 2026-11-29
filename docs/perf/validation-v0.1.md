# v0.1 local validation — 2026-11-29

The complete foundation was measured at `f05dd4e` on the reference i9-7980XE,
RTX 3090 (Vulkan, NVIDIA 550.163.01), Linux 6.12.111 and Rust 1.100.1.
This includes the prerequisite review fixes and the v0.2 navigation foundation.
Documentation commits do not change measured code.
All reported scenarios use release builds. `results-v0.1.json` is the actual
performance harness output, including imported graphical measurements.

## Reproduce

```sh
cargo run --release --locked -p noumena_client -- \
  --seed noumena --bench-view 30 --bench-out /tmp/view.json \
  --bench-screenshot /tmp/view.png
cargo build --release --locked -p noumena_client --example startup_probe
python3 tools/perf/scripts/client_startup.py \
  --binary target/release/examples/startup_probe \
  --screenshot /tmp/menu.png --out /tmp/startup.json
cargo run --release --locked -p noumena_perf -- run \
  --include /tmp/view.json --include /tmp/startup.json \
  --check docs/perf/budgets.toml --version 0.1 \
  --out docs/perf/results-v0.1.json
```

Use new capture/result paths for each startup run. With a custom Cargo target
path, point the startup launcher at that target's example. The production-feature
client is statically linked; dev builds additionally need Cargo's dynamic library
environment. The viewport run counts actual surface presentations after the full
4 × 3 × 5 view arrives and warms up. It does not count main-thread updates as FPS.
The main-menu probe measures a fresh process through actual GPU capture and exit,
an upper bound including image encoding/shutdown. It waits for queued shader
pipelines to finish before capture and exit; immediate exit during compilation
crashed in the NVIDIA driver on one earlier run. The final corrected run closed cleanly
in 1,416 ms; that result is recorded. It does not flush the OS cache.
The PNGs were inspected: terrain/faded drops and readable HUD in the view; normal
World menu, editable fields and New world/Save/Load/Quit controls at startup.

The load benchmark creates 500 modified chunks through production Save, then
measures Load, saved camera reset and 60 actual slice deliveries (61,440 tiles).
Twelve payloads are read initially and 488 remain cold; a later pan reads one more.
The flood runs 1,800 actual ticks and must reach the six-chunk tunnel's outlet
at x=223. Its memory metric counts world data, not total process/GPU memory.
The idle fixture streams 60 slices and waits for a seven-unit water drop to move
into its lower cell and settle. It then times 10,000 ticks (37 through 10,037)
with 12 visible chunks, 30 resident chunks including the margin, zero unsettled
chunks and 2,027,592 bytes of world data. It measured 14,077 ticks/s. The separate
empty-world baseline retains zero resident chunks. These are distinct workloads.

## Other checks and limits

- Forced local `moon run :ci` completed all 12 tasks: 292 tests passed, one existing
  release-only generator timing test skipped in debug. The compile-fail API doctest and lint passed.
- The cached governance executable initially carried an old snapshot's compile-time
  root. Its package was rebuilt and the forced check passed all 25 actual roots.
  Manual checks also passed the explicit workspace path.
- Both normal and dev client suites passed 43 tests. Native PointerPress and keyboard
  dispatch typed the world seed and save name; Activate events exercised
  Save -> New world -> Load in an isolated project data directory.
- Split-frame load replies, off-center camera admission, malformed palette rejection,
  corrupt deferred payloads, tracked raw chunk replacement and output failures have
  regression coverage. Known-open shaft arrival/eviction updates rim shading.
- The terminal u64 tick round-trips through saves; further direct or driven ticks
  pause and report an error before mutation. Paused developer edits refresh status.
- The mid-flood test compares every resumed tick through 600 using both original
  format1 and indexed format1 saves. Offscreen flow remains simulated.
- Save fuzzing at `4d9453d`: 459,615 runs over 61 seconds without a crash, seeded with legacy/indexed
  saves and raw compressed chunks. Both loader APIs and deferred resolution run.
- The 65,536-entry Postcard index benchmark measured 9.079 ms write/10.978 ms open;
  see ADR 0009 for the workload and interpretation.

This is local scripted and GPU evidence. A human interactive mountains/caves/
breach/save/load demo has not been recorded, and the exit checklist leaves it open.
Hosted CI for a future merge commit, ADR merge, alpha artifacts and final release
status remain unclaimed. The separate homelab CI migration was not changed.
