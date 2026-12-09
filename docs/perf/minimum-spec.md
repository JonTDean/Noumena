<!-- SPDX-FileCopyrightText: 2026 Noumena contributors -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Player Minimum Hardware Specification (v0.10 / v1.0)

Noumena targets smooth 60 FPS rendering and `>= 60 ticks/s` (1× game speed) on modest desktop and laptop hardware while scaling to `3×` (`>= 180 ticks/s`) on the reference machine.

## Minimum Specification (1× Speed, 1080p @ 60 FPS)

| Component | Minimum Spec | Recommended / Reference |
|---|---|---|
| **CPU** | 4-core x86_64 or ARM64 @ 2.4 GHz (e.g., Intel i5-8250U / AMD Ryzen 3 3200U / Apple M1) | 8+ cores @ 3.0+ GHz (Reference: Intel i9-7980XE) |
| **Memory** | 8 GiB RAM (server + client peak `< 1.5 GiB`) | 16 GiB RAM |
| **GPU** | Vulkan 1.2 / Metal / DX12 integrated GPU (2 GiB shared VRAM) | Dedicated Vulkan 1.3 GPU (4+ GiB VRAM) |
| **Storage** | 500 MiB free SSD space (saves `< 20 MiB` compressed) | NVMe SSD |
| **OS** | Linux (Debian 12+ / Ubuntu 22.04+), Windows 10/11 64-bit, macOS 13+ | Linux 6.x (Vulkan) |

## Qualification Scenario (`v1-minspec`)

The `v1-minspec` harness exercises all v0.1–v0.10 systems concurrently:
- 500 working colonists + living settlement subsystems
- 50 concurrent emergent events
- 2 active word-generated background worlds
- 40 active raiders in spatial-hashed combat
- Full Save Format v8 round-trip with identical world state hash verification
