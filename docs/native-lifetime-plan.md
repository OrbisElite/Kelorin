# Native Lifetime Reclamation — Record

© Orbis Elite, Inc.

This plan is complete. The current contract is in
[native-memory.md](native-memory.md).

| Phase | Outcome |
| --- | --- |
| A — reclaim storage of values that never leave a block | Delivered in 0.13.0, then removed |
| B — native diagnostics with statement sites and codes | Delivered (`tests/native-diagnostics.sh`) |
| C — long-running programs, including cycles | Delivered as a tracing collector (`tests/native-collector.sh`) |

Phase A restored an allocation mark at the end of a block when the compiler could
prove that no value left it. Function calls and most assignments defeated that
proof, so programs that ran long enough still exhausted a fixed arena. The
collector covers every case phase A covered, which made the analysis, the free
list and the separate arena sizes unnecessary.

## Open work

- Shorter pauses. A collection currently stops the program until it finishes.
- Returning unused blocks to the host.
- Precise stack maps, which would remove accidental retention by integers.
