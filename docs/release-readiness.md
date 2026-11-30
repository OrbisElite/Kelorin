# Release Readiness

© Orbis Elite, Inc.

## Distribution decision

**0.13.0 is a development distribution.** It delivers a native `.kn` compiler driver,
native file/process services and native compiler reproduction on the development
host. It is not an accepted production platform for every application domain.
Readiness is established by recorded evidence, not feature count or generation
identity alone. Kelorin remains an independent general-purpose language.

| Gate | Current evidence | Required next acceptance |
| --- | --- | --- |
| Compiler core | Bytecode and native reproduction; application parity | Larger real projects, diagnostics and compatibility policy |
| Memory | Bounded compiler profile; transient bootstrap storage released | Reclaiming native lifetime policy and long-running workloads |
| File boundary | Native staged publication and failure injection | Current target execution, crash/recovery and filesystem matrix |
| Toolchain | Linux 1.75.0 and Intel Mac pinned 1.99.1 acceptance | Broader host matrix and release signing policy |
| Targets | Linux and Intel Mac native execution; both assembly targets | Further architectures and backends |
| Distribution | Source archive and checksums | Signed binaries where required, clean installs, upgrades and rollback |
| Desktop/editor | Preserved adapters and artwork | Actual icon, association, preview and editor behavior |
| Ecosystem | Defined global roadmap | Registry, language server, formatter, debugging and upstream detection |
| Robotics/humanoids | Intended application domain | Hardware, timing, fault handling and system-level safety evidence |

The Rust bootstrap remains available for seed recovery and bytecode execution.
Native compilation after the seed does not require its VM, but system assemblers,
linkers, loaders and OS interfaces remain required. No universal icon registration,
performance superiority, formal correctness, real-time deadline or zero-defect claim
is made. `LICENSE` retains its separate review status.

## Before publication

Retain the previous working distribution. Run the complete tests and reference
corpus on each declared target, record exact OS/toolchain versions and resolve
failures. Use fresh destinations, verify package checksums, and test an independent
installation. Keep the public support matrix narrower than the tested matrix until
release ownership, vulnerability reporting, compatibility and update policies are
operational. See [building](building.md) and [acceptance](native-acceptance.md).
