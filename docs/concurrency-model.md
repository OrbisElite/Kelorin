# Concurrency Model — Draft

© Orbis Elite, Inc.

Status: specification draft only. No runtime workers ship in this release.
Implements after host I/O (env/stdio/clock/TCP) is green on VM and native.

## Goals

1. Keep deterministic single-threaded programs as the default.
2. Add bounded concurrency without shared mutable heaps by default.
3. Fail closed on unbounded thread creation, races, and blocking deadlocks.

## Layers

### Sync (available first)

- Existing sequential evaluation remains the only execution mode until workers land.
- Host blocking calls (`sleep_ms`, TCP accept/read, file I/O) run on the caller
  fiber/thread; they do not create implicit concurrency.
- Libraries should treat clock and sleep as scheduling primitives for polling
  loops, not as a substitute for a scheduler.

### Bounded workers (planned)

| Rule | Contract |
| --- | --- |
| Spawn | Explicit `worker_spawn(fn, argument)` style API; non-capturing function values only at first |
| Cap | Fixed per-process worker ceiling (proposed: 32); excess → `result_error("capacity", …)` |
| Mailbox | Each worker has a bounded message queue (proposed: 256 messages, 64 KiB payload total) |
| Shared state | No shared mutable Kelorin values across workers in v1; communicate by copy/message |
| Join | Explicit join/cancel with timeout derived from `clock_now_ms` / `sleep_ms` |
| Failure | Worker panic becomes a result error to the owner; process does not silently continue |

## Native profile notes

- Native already supports **non-capturing** function values (schedule-index
  boxes). Capturing closures remain unsupported and stay fail-closed.
- Worker entry points must therefore be top-level functions until a later
  capture model exists.
- Real-time / robotics scheduling is **out of scope** until this model is
  implemented and measured.

## Acceptance when implementing

1. VM and native share the same worker result codes and capacity ceilings.
2. Stress tests prove the spawn and mailbox ceilings.
3. Generation identity tests remain green after the feature lands.
4. Docs update `LANGUAGE_SPECIFICATION.md` and remove “draft only” from this file.
