# Agent Note: Two-tier garbage collection with monotonic entity IDs

Status: implemented

## Problem

Entities are deleted continuously during the simulation (cell death, attacks, edits), while pointers to them are copied into neighbour grids, connections and creature state. Reclaiming dead entries must keep iteration arrays dense for the next tick, must not break references that outlive deletions (`ancestorId`, `lastAbsorbedObject`, lineage statistics), and must keep pointer/array remapping correct when the heap itself is compacted. Running a full compaction every tick would be O(N+E) plus many pointer rewrites per tick.

## Decision

Entity IDs come from one monotonic 64-bit counter shared by cells, particles, creatures and genomes (`source/Base/Ids.h:5-9`, `CudaNumberGenerator.cuh:104-105`); IDs are never recycled and are only adapted upward on load by `atomicMax` (`DataAccessKernels.cu:1165-1213`). Each tick, garbage collection compacts the `Array<Object*>` and `Array<Energy*>` pointer arrays using block-local counts and `atomicAdd` writes (`GarbageCollectorKernels.cuh:29-64`), then swaps them on the device (`GarbageCollectorKernels.cu:109-118`). A full heap compaction runs only when heap usage exceeds half its capacity (`GC.cu:315-322`); the host checks the returned boolean via `cudaDeviceSynchronize` and `copyToHost` (`GarbageCollectorKernelsService.cu:28-29`). When it runs, old objects store their new offset in `tempValue1` in step 1 (`GC.cu:15-37`), connections are rewritten to `newHeapStart + target->tempValue1` in step 2 (`GC.cu:39-57`), and genomes/creatures are deduplicated with sentinel values in `genomeIndex` / `creatureIndex` (`GC.cu:186-313`). Data-manipulation paths always run the full compaction unconditionally (`GarbageCollectorKernelsService.cu:61-88`).

## Consequences

- Dense iteration arrays after every tick, while pointer rewriting stays amortized to a 50%-usage threshold.
- ID references never collide with reused slots, which is required by lineage statistics and `ancestorId`.
- There is at least one host-device synchronization per tick for the compaction decision, plus the constant-memory swap path; this is a known throughput limit.
- The sentinel protocol makes compaction safe under parallel copying, but requires every referencing structure (spawning-point genome lists, constructor spawning-point indices, neural nets, memory entries) to be remapped by an explicit kernel.

## Alternatives considered

- Compact and rewrite the heap every tick: simpler single code path, but adds a second O(N+E) pass and mass pointer rewriting to every tick.
- Reference counting per heap object: allows immediate reclamation, but atomics on every neighbour/connection pointer update would dominate the hot SPH and connection kernels.
- Stable integer handles with a generation table: avoids pointer rewriting entirely, at the cost of an indirection layer on every access and a much larger change to `ObjectConnection` and `NeuralNet` storage.
