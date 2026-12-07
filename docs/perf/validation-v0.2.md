# v0.2 local validation — 2026-11-29

Release measurements use source `be8f9c3071eefe024583ab59ded0dab7c6040e4d` on the i9-7980XE reference machine, 18 cores / 36 threads, 62.5 GiB RAM, Linux 6.12.111, Rust 1.100.1 and LLVM 23.1.5. The RTX 3090 used Vulkan and NVIDIA 550.163.01. Each headless scenario ran in its own process, in sequence. The two builds exercise the standalone server dependency graph and the feature union used by the graphical client. The gate passed separately in both builds.

| Measured scenario | Perf package alone | With client features | Required |
|---|---:|---:|---:|
| 10,000 grazers with 20,000 founding plants | 236.27 TPS | 231.34 TPS | ≥180 TPS |
| 50,000 founding plants | 473.77 TPS | 457.00 TPS | ≥180 TPS |
| 10,000 grazers and 50,000 plants together | 242.45 TPS | 238.16 TPS | ≥180 TPS |
| Cross-level path p99 | 0.005231 ms | 0.005388 ms | ≤1 ms |
| Default ecology soak | 100,000 ticks | 100,000 ticks | 100,000 ticks with turnover and bounded nonzero populations |

The machine-readable results retain process wall time, peak RSS, elapsed simulation time, the compiler, build command, executable digest and exact scenario command. All four population scenarios had identical final world hashes across both feature sets and the pre-optimization reference. [Standalone results](results-v0.2.json) · [Client feature results](v0.2/client-features.json)

## Population measurements

All scale runs use seed 0 on normally generated terrain. The real seeders placed every requested founder. The 384 × 384 habitat starts at (2265, 1872) with caps of 512 plants and 128 grazers per chunk. Growth, aging, hunger, movement, reproduction and tier cadences use production defaults. Each run sends one normal default-zoom, reference-viewport request centered on the fresh populated focus at (2455, 2063, 45) for combined. Each scale run includes 64 warmup updates, followed by one timed window of 1,024 actual server ticks. The clock includes preflight, all authoritative systems, protocol projection and change tracking, status hashes, message draining and population accounting. Founding, plugin setup and the final verification hash are outside that window.

| Population scenario | Plants / grazers at tick 0 | At start of timing | At tick 1,088 | Final active plants / grazers | Final ambient plants / grazers |
|---|---:|---:|---:|---:|---:|
| Animals | 20,000 / 10,000 | 20,283 / 10,000 | 86,665 / 17,548 | 19,755 / 3,379 | 66,910 / 14,169 |
| Plants | 50,000 / 0 | 50,621 / 0 | 86,726 / 0 | 19,756 / 0 | 66,970 / 0 |
| Combined | 50,000 / 10,000 | 50,579 / 10,000 | 86,726 / 17,590 | 19,756 / 3,435 | 66,970 / 14,155 |

The combined run grew by 36,726 plants and 7,590 grazers and drained 15,068 measured messages. The shorter scale windows recorded zero deaths. In combined, 198 navigation maps held 57,298,560 bytes in dense shape and region-label allocations. World tile storage held 14,955,144 bytes. Peak process memory including all allocations reached 119,736 KiB standalone and 122,380 KiB with client features. The cache can grow further as grazers visit new origin chunks.

The soak uses the normal fresh seed-0 world, 32 × 32 habitat starting at (2441, 2048), 256 plants and 32 grazers per chunk, 64-tick plant batches, four ticks per biomass unit, maximum biomass 32 and plant lifespan 6,144 ticks. There is no camera input, warmup or stream subscription. Grazers make ambient decisions every 64 ticks after the founder phase. Each tick checks every position against the habitat and counts occupants per chunk. New IDs and living records independently reconcile births and deaths.

| Species | Initial | Minimum | Maximum | Births | Deaths | Final |
|---|---:|---:|---:|---:|---:|---:|
| Meadow grass | 96 | 96 | 512 | 8,608 | 8,192 | 512 |
| Meadow grazer | 16 | 16 | 64 | 1,398 | 1,350 | 64 |

The allocator advanced from 112 to 10,118. The final world hash was `337499244268091169`. The standalone soak measured 3.689 s, and the client-feature soak measured 11.279 s. The result applies to the default seed and recorded input trace.

## Cross-level paths

The generator currently supplies no naturally occurring stairs or ramps. Twelve authored, isolated lanes in a clipped 64 × 26 × 6 domain each cross the x=32 chunk boundary by matched stairs, an east-facing ramp, or a directed two-level drop. The query returns 41–64 actual edges. Each result is checked for both endpoints, the required height transition and every legal edge after the timing stops.

There were 24 rounds and 864 successful samples, evenly split across the three transition types. Each round used 12 first queries on a fresh domain, 12 warm repeats and 12 first queries after a real topology edit and rebuild. The nearest-rank p50/p95/p99 were 3.747/4.805/5.231 µs standalone and 3.665/4.861/5.388 µs with client features. Domain construction and refresh were timed separately across 48 builds, with p99 0.406 and 0.403 ms respectively. The query budget applies to the path call after domain preparation. These measurements describe the authored lanes, including cache hits and full uncached searches.

## Profiling and source equivalence

The following profiling measurements precede the whole-branch repairs. The original acceptance source was `755a573`. The first standalone combined run reached 84.49 TPS. Temporary scoped timers on the same fixture measured 4.885 s in 171 status hashes and 5.091 s in animal decisions over a 12.278 s interval. Food selection used 4.084 s, including 2.244 s in 25,219 full-radius index queries. Actual path attempts accounted for 0.082 s. Warm navigation preparation used 0.401 s and domain selection used 0.214 s. During the separate 64-tick warmup, navigation preparation took 1.093 s. Timers were removed before final measurement.

Batching the original little-endian record fields into hash updates raised combined throughput to 125.57 TPS. Searching the nearest squared-distance shells in stable ID order before the full eight-tile query raised it to 242.16 TPS. The client-enabled feature union initially reached only 100.10 TPS. Its scoped profile took 6.897 s inside ticks, including 3.074 s in plant work and 2.539 s in animal work. Running the already ordered simulation schedule on its driver thread raised that build to 235.50 TPS in the isolated comparison. Decision cadences, food range, biological parameters, cache invalidation and the pre-tick fault barrier remain covered by replay and admission tests. The underlying decisions are recorded in [ADR 0011](../adr/0011-ecology-navigation.md).

## Local integration and graphics

The native seed-0 probe opened the 1280 × 720 app, panned and changed levels, saved, moved the camera again and loaded. The saved camera returned to level 46, min (2427, 2040), tick 0. Grazer 101 moved from (2455, 2077, 45) to (2455, 2076, 45) after resume. At tick 30, the view contained 86 plants and 13 grazers. The retained frame shows the paused level-46 view with individually visible grass and grazers, faded lower terrain, and an authoritative HUD of 96 plants and 16 grazers. Binary review covered the 48,149-byte PNG (SHA-256 `a255de47996ad5ab562482056939dd678f92b50f4b0944caaf50381a6b615332`). The capture protocol waits for the shader pipeline cache to become idle before shutdown. [Inspected populated capture](v0.2/habitat.png)

The regular menu startup probe completed in 1,416.8 ms. The 1920 × 1080 release benchmark measured 10,913 presented frames in 30.000 seconds, or 363.76 FPS. The full v0.1 budget rerun on the same integrated source is retained separately. [Foundation regression measurements](v0.2/foundation.json)

The final workspace run passed all 12 forced tasks. Nextest passed 360 tests and skipped one release-only guard. The full workspace gate ran implementation and save-continuation tests, including per-tick replay across contested feeding, reproduction, death and demotion. CI includes the compile-fail storage interface doctest, strict Clippy and explicit workspace governance. The generation guard also passed in release. This is local scripted evidence. Independent whole-branch review and the scoped repair review accepted the implementation through `d8837fe`. The final repair review verified checked terrain input failures, camera ownership across server entry points, mortality continuation, process-isolated reproduction and complete delivery ranges. A human interactive demo, hosted CI for the delivery branches, merge and publication remain open.

## Reproduce on the reference workstation

Use distinct output directories and copy each binary immediately after its build. Cargo uses the same output filename for different resolved feature sets. The per-result provenance records the binary that actually ran.

```bash
set -eu
export CARGO_TARGET_DIR=/home/jdean/.cache/noumena-target
export DISPLAY=:1 WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000
mkdir -p /tmp/noumena-v02-replay/{headless,client}
cargo build --release --locked -p noumena_perf
cp "$CARGO_TARGET_DIR/release/noumena-perf" /tmp/noumena-v02-replay/headless/perf
sha256sum /tmp/noumena-v02-replay/headless/perf
cargo build --release --locked -p noumena_perf -p noumena_client --bins --examples
cp "$CARGO_TARGET_DIR/release/noumena-perf" /tmp/noumena-v02-replay/client/perf
sha256sum /tmp/noumena-v02-replay/client/perf
python3 - <<'PY'
import json, os, subprocess
from pathlib import Path

scenarios = ["animals-10k", "plants-50k", "ecology-combined", "path-cross-level", "ecology-soak"]
for mode in ["headless", "client"]:
    output = Path("/tmp/noumena-v02-replay") / mode
    perf = str(output / "perf")
    inputs = []
    for scenario in scenarios:
        result = str(output / (scenario + ".json"))
        child = subprocess.Popen([perf, "run", "--scenario", scenario, "--out", result])
        _, status, usage = os.wait4(child.pid, 0)
        child.returncode = os.waitstatus_to_exitcode(status)
        if child.returncode:
            raise SystemExit(child.returncode)
        (output / (scenario + ".rss.json")).write_text(
            json.dumps({"peak_process_rss_kib": usage.ru_maxrss}) + "\n"
        )
        inputs.extend(["--include", result])
    subprocess.run([perf, "run", "--scenario", "empty-world", *inputs, "--check",
                    "docs/perf/budgets.toml", "--version", "0.2",
                    "--out", str(output / "checked.json")], check=True)
PY
capture=/tmp/noumena-v02-replay/client
"$CARGO_TARGET_DIR/release/examples/ecology_probe" "$capture/life"
python3 tools/perf/scripts/client_startup.py --binary "$CARGO_TARGET_DIR/release/examples/startup_probe" \
  --screenshot "$capture/menu.png" --out "$capture/startup.json"
"$CARGO_TARGET_DIR/release/noumena-client" --seed noumena --bench-view 30 \
  --bench-out "$capture/view.json" --bench-screenshot "$capture/view.png"
"$capture/perf" run --scenario idle-world --scenario new-world-first-view \
  --scenario load-500-chunks --scenario dam-break-6-chunks --scenario dam-break-memory \
  --include "$capture/view.json" --include "$capture/startup.json" \
  --check docs/perf/budgets.toml --version 0.1 --out "$capture/foundation.json"
moon run :ci --force
cargo test --release --locked -p noumena_world --test worldgen generate_takes_under_two_seconds
```
