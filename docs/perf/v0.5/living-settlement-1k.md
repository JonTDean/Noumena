<!-- SPDX-FileCopyrightText: 2026 Noumena contributors -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# v0.5 Performance Qualification — `living-settlement-1k`

Measured in `--release` on the reference machine (`Intel i9-7980XE`, `62.5 GiB` RAM) via:

```sh
noumena-perf run --scenario living-settlement-1k --version 0.5 \
  --out docs/perf/v0.5/results-v0.5.json --check docs/perf/budgets.toml
```

## Measured Results (`docs/perf/v0.5/results-v0.5.json`)

| Metric | Measured | Budget | Result |
|---|---:|---:|---|
| Sustained throughput (5,120 ticks) | **46,101.40 ticks/s** | `>= 180 ticks/s` | PASS |
| Tick p95 | **0.186 ms** (`186 µs`) | `<= 16.67 ms` | PASS |
| Warm load | **9 ms** | `<= 5,000 ms` | PASS |
| Local inspector (128 rows) | **0.454 ms** (`454 µs`) | `<= 100 ms` | PASS |
| Decision fairness (max age) | **15 ticks** | `<= 120 ticks` | PASS |
| Active settlement scale | 1,000 pawns · 500 rooms · 10,000 lots · 20,064 edges · 320 facts | All active | PASS |
