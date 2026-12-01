# Native Lifetime Reclamation — Implementation Plan

© Orbis Elite, Inc.

Status: Phase A watermark reclaim is accepted (`tests/native-lifetime.sh`).
Phase B statement sites / coded native diagnostics are accepted
(`tests/native-diagnostics.sh`). Freelist growth reclaim is active
(`Lkn_allocate` / `Lkn_free`, list/map capacity return) with native generation
identity green (`tests/native-freelist.sh`, `tests/native-generations.sh`).
Service profile is a distinct 256 MiB tier (`--service`). This document does
not claim a tracing GC.

## Current model (0.13.0)

- Process-owned arena (64 MiB ordinary / 512 MiB compiler profile)
- Scope exit, rebinding, list pop, and map removal **do not** reclaim storage
- Cycles remain allocated until process exit
- Visit budgets bound work; they are not a GC

See [native-memory.md](native-memory.md).

## Goal

Enable long-running native programs without unbounded arena growth, while
preserving generation identity, acceptance suites, and deterministic failure.

## Phase A — reclaim uncaptured locals (first safe cut)

1. Track lexical scopes that never escape into closures (native profile still
   lacks first-class closures; this simplifies ownership).
2. On scope exit, return unused local slots’ heap boxes to a free list inside the
   same arena (bump pointer + freelist hybrid).
3. Keep collection descriptors alive while aliases exist; reclaim only when the
   last live reference count for a non-cyclic value reaches zero **or** when the
   value is known uncaptured and is popped/replaced.

Acceptance:

- Existing `tests/native*.sh` remain green
- New cases: tight loops allocating temporary text/lists that previously
  exhausted the arena now complete within the ordinary 64 MiB budget
- Generation assembly identity unchanged for fixed inputs

Primary files (expected):

- `compiler/selfhost/native_runtime.kn`
- `compiler/selfhost/native_values.kn`
- `compiler/selfhost/native_collections.kn`
- `tests/native-values.sh` / new `tests/native-lifetime.sh`

## Phase B — structured native diagnostics with source locations

1. Thread module path + line/column through native runtime failure paths.
2. Print `path:line:column: code: message` consistent with VM diagnostics.
3. Keep status codes stable (1 for language failure, 2 for publication failure).

Acceptance: negative tests assert location presence; positive programs unchanged.

## Phase C — measured long-running policy

Only after A+B: optional tracing or deferred cycle breaking for maps/lists,
benchmarks in `benchmarks/`, and an explicit “service profile” capacity table.

## Non-goals for the first cut

- Claiming a full tracing GC
- Changing bytecode VM memory policy in the same change
- Robotics / real-time hard deadlines
