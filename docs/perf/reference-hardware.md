# Reference hardware

Every performance budget in [`budgets.toml`](budgets.toml) is measured on this machine, with a release
build (`cargo run --release`). Nightly CI runs on the same machine track regressions against the previous
night; budget checks before a milestone release run here too, with the results committed to `docs/perf/`.

| Part | Value |
|---|---|
| CPU | Intel Core i9-7980XE, 18 cores / 36 threads |
| RAM | 62 GB |
| GPU | NVIDIA GeForce RTX 3090 |
| OS | Debian 13, Linux 6.12 |
| Toolchain | rustc 1.100.1, release profile |

A player minimum spec is set in v0.9.
