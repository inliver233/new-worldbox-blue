# Agent Note: Device-resident array headers keep CUDA graphs stable across growth

Status: implemented

## Problem

The simulation keeps entity collections in `Array<T>` whose backing storage must grow while kernels are already captured into `cudaGraphExec_t`. A graph bakes the kernel argument values and device addresses captured at instantiation time, so a host-side resize that rewrites a host struct field would force re-capturing every graph on every growth step. The engine also lets kernels append new entities (cells, particles, connections) without a host round trip, which is impossible if length and capacity live only in host memory.

## Decision

`Array<T>` stores `_capacity`, `_numEntries`, `_numOrigEntries` and the `T** _data` indirection in device memory (`source/Engine/Impl/Kernels/Array.cuh:20-25`). Kernels append through `atomicAdd(_numEntries)` and growth rewrites only the device pointer value, leaving the embedded `Array` struct's address and the `SimulationData` constant-memory copy unchanged; `swapContent` also runs on the device (`Array.cuh:126-131`). `Heap` allocations are 32-byte aligned bump allocations (`Array.cuh:172-201`). Growth happens only every 10 ticks (`SimulationCudaFacade.cu:948-951`) and is routed through the garbage collector: resize temp arrays, copy/compact entities into them, then swap (`SimulationCudaFacade.cu:971-1001`). Graph caching keys on `CudaGraphConfig{timestepMod3, executeCellFunction, hasLayers, rigidityEnabled, numBlocks}` rather than data pointers (`SimulationKernelsService.cuh:14-24`).

## Consequences

- Resizing does not invalidate captured graphs, and kernels can self-append entities without host involvement.
- Host-side reads of length or capacity become blocking `cudaMemcpy` D2H calls (`Array.cuh:96-114`), so they are confined to the 10-tick resize check, statistics and serialization.
- Overflow in `Array::getSubArray` / `getNewElement` is a hard `ABORT()` (`Array.cuh:139-162`), so the heuristic capacity bounds such as the `processMemory` estimate (`SimulationData.cu:135-138`) must be conservative.
- Growth piggybacks on a full heap compaction, so a resize can cost O(N+E) even when only pointer arrays needed more room.

## Alternatives considered

- Store headers on the host and rebuild or re-capture graphs after each resize: simple, but turns every growth into a host-visible event and breaks the "no host in hot loop" flow.
- Use managed or pinned host-mapped headers: would allow host access without an explicit copy, but adds page-fault/coherence hazards and is not used anywhere in `source/` (no `cudaHostAlloc` hits).
- Replace pointer arrays plus heap with stable integer handles and generational slots: removes the need to rewrite pointers during compaction, but adds an indirection in every hot neighbour/connection access, which the 40-byte `LightObject` mirror is designed to avoid (`Entities.cuh:832-874`).
