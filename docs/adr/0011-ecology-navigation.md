# 0011 — Bounded ecology, navigation and exact continuation

Implemented locally on 2026-11-29. Publication and release review remain open.

## Terrain and routing

A navigation snapshot covers an inclusive, clipped tile box. Actors stand on floors, ramps and stairs. Open air and solids cannot support a standing waypoint. Magma blocks traversal, as does water deeper than two units. Plants additionally require dry grass or soil. On a level, an actor can step to a cardinally adjacent walkable tile. An oriented ramp connects to a supported tile one level higher in its facing direction. Vertically matched stairs connect in both directions. A drop crosses an adjacent open shaft to its first supporting tile, at most four levels below the lip. A drop is a directed edge. These rules let planning and movement agree about each step.

Within each chunk and absolute level, cardinally connected components form regions. Directed portals retain their actual endpoints. Region traversal followed by local refinement returns a complete sequence, with explicit errors for invalid endpoints, no route and exhausted work. Logical expansion counts apply to cache hits, preserving the same decision after eviction or restore. Slice revisions cover topology changes to walls, liquids and links. The pre-tick terrain barrier covers the entire demand of due work, including shaft cells and food within the eight-tile radius on all axes. An unreadable required chunk stops the tick before any authoritative mutation. Plants and animals act on start-of-tick terrain, followed by liquids and chunk lifecycle.

Each visited grazer origin chunk may retain a derived map with an eight-tile halo. A full interior map spans 48 × 48 × 32 tiles. This trades bounded local searches and low warm-query latency for memory proportional to visited origins. Complete route availability is limited to the declared domain. The measured storage and rebuild costs appear in [local validation](../perf/validation-v0.2.md).

Low-level logical hash functions require validated inputs. Server status, save and developer terrain edits validate external compressed inputs before consuming them; indexed save commitments remain cold. A future caller that directly installs compressed bytes must call `validate_hash_inputs` before using the logical hash primitives. This preserves the existing low-level API while keeping input failures explicit at the server boundary.

## Populations and time

Fresh worlds establish one seed-ranked, bounded surface habitat, then independently rank grass and grazer founding sites. Both species share an ascending ID space. Per-chunk caps, finite food and stable contention order constrain reproduction. Grass regrows, spreads and dies in staggered chunk batches. Grazers move, seek food, rest, reproduce and die. Elapsed accounting and absolute deadlines capture time between decisions. A directed route, including an unreachable closer food candidate, must resolve to the same choice after navigation rebuild.

The requested camera region is clipped into compact inclusive chunk bounds. Grazers decide every four ticks inside its one-chunk margin and every 64 ticks outside it. A pending decision retains its deadline through a view change. At its next decision, the animal accounts elapsed time exactly once and schedules its next deadline in the current tier. Plants keep the same chunk-batch cadence across tiers. This bounds work while allowing the camera input to influence future ecology reproducibly.

The fixed tick's plant, animal, liquid and lifecycle stages run in explicit order on the simulation driver thread. Enabling Bevy's multithreaded ECS executor through the client raised cost on this chain of stages sharing the same world. With the same populated protocol workload and identical final hash, combined throughput rose from 100.10 to 235.50 TPS in the controlled executor comparison. The renderer and other app schedules keep their existing executors. Adding independent simulation systems in a later milestone will require an explicit decision about parallel execution, with renewed determinism and throughput measurements.

## Save and presentation

Format 2 stores configuration, habitat, IDs, authoritative records and deadlines, grazer intent, and the compact tier bounds. The bounds can describe arbitrary subscriptions independently of the saved camera tile and delivered terrain. Accepted loads rebuild spatial, schedule and navigation indexes while preserving the saved camera and effective tier until new input. Format-1 saves retain terrain and liquid timing and migrate with empty ecology. An established empty habitat continues through a save without reseeding.

The initial camera focuses on an inhabitant near the habitat center so a player can see a fresh colony's surroundings. A load restores the player's saved view. Subscribed chunk levels stream ordered full terrain followed by paged life replacements. An empty life baseline on full terrain starts each renewed subscription. Each life page contains at most 128 records. Up to 16 ecology slots share a 64-slot update with terrain. Visual queues, route caches and spatial indexes are derived and excluded from authoritative hashes.
