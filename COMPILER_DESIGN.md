# Compiler Design

© Orbis Elite, Inc.

## Active implementation

Compiler 0.13.0 retains the default bootstrap and virtual machine in Rust, using only its standard
library. `compiler/rust/main.rs` denies unsafe code in the crate; the only
exceptions are `compiler/rust/host_wait.rs`, which waits for sockets, and
`compiler/rust/host_tls.rs`, which calls the TLS library of the host. The
engine is independent of application-specific infrastructure and hosted services.

| File | Responsibility |
| --- | --- |
| `compiler/rust/main.rs` | Command validation, source/bytecode workflows, and process exit status |
| `compiler/rust/frontend.rs` | Lexical scanning, direct instruction emission, and canonical module graph |
| `compiler/rust/program.rs` | Program representation, source validation, diagnostics, budgets, and bytecode persistence |
| `compiler/rust/runtime.rs` | Values, environments, closures, execution, checked arithmetic, and calls |
| `compiler/rust/collector.rs` | Mark-and-sweep reclamation of unreachable application values |
| `compiler/rust/data.rs` | Mutable lists, ordered maps, indexing, and Unicode text operations |
| `compiler/rust/io.rs` | Explicit results, immutable bytes, and bounded exclusive file operations |
| `compiler/rust/project.rs` | Offline initialization and descriptor validation |
| `compiler/rust/tests.rs` | Malformed bytecode and runtime-boundary acceptance |
| `compiler/selfhost/` | Self-compiling bytecode compiler core and bounded native module/data backend |
| `compiler/rust/kelorin_compiler.rs` | Captured sources, compiler selection, generation orchestration, and host bridge |
| `compiler/rust/native.rs` | Native check/build/emit, assembler invocation, and no-replace publication |
| `bootstrap/` | Preserved C implementation for optional compatibility comparisons |

## Frontend and execution

The default bootstrap frontend reads UTF-8 source without NUL bytes and uses
byte-based columns. It emits bytecode directly. The selectable `.kn` compiler
uses retained syntax and verified lowering; general static typing and a shared
incremental semantic engine remain unfinished. Module paths are canonicalized
before graph lookup. Cyclic imports are rejected. Imported modules initialize
once and expose only explicitly exported bindings.

The VM preserves lexical scope, closures, mutable and immutable bindings,
short-circuit boolean operators, and checked signed 64-bit arithmetic. Runtime
type errors retain source location. It interprets project-owned bytecode rather
than generating native application instructions.

## Values and ownership

Per-run arenas own environments, closures, lists, maps, and result envelopes.
References between these objects are integer indices, so language-level cycles
do not form ownership cycles. Text and bytes have shared immutable storage.
Lists and maps preserve reference identity; maps retain insertion order for
observable enumeration and compact removed-entry slots. Result envelopes retain
identity and may contain mutable payload references. Byte equality compares
contents. During application execution a tracing collector reclaims unreachable
arena entries, including cycles, between instructions.

File handles close through scoped ownership. Expected file-operation failures
return result values; invalid API use remains a runtime diagnostic. Existing
output files are protected by exclusive creation.

## Serialized program boundary

Bytecode format 4 begins with `KELBC004` and stores little-endian counts, constants,
module records, function records, and instructions with source locations. The
loader bounds counts and validates text, references, branch targets, entries,
operand limits, the final halt, and the file boundary before execution. Dynamic
stack and scope checks reject malformed executable sequences.

The format remains experimental. Reference comparisons establish byte-for-byte
output over the tested corpus; no formal proof of equivalence is claimed. Source
paths are currently embedded as canonical paths, so builds at different source
locations need not produce identical bytecode.

## Resource policy

See [bootstrap migration](docs/bootstrap-migration.md) for exact limits, allocation
accounting, host I/O boundaries, and differences from the C reference. Resource
accounting is a bounded development policy, not a process sandbox or RSS cap.

## Self-hosting and tooling

The `.kn` compiler core can compile and reproduce itself in bytecode form. The
[compiler generation contract](docs/compiler-generations.md) records exact
comparisons, capacity profiles, and saved-seed rebuilding. The remaining runtime,
native-backend, tooling, and portability work is described in the
[development contract](docs/self-hosting.md). Native adapters and preview rendering remain
separate host-specific components.

Retained syntax is specified separately in [syntax-parser.md](docs/syntax-parser.md).
The default bootstrap still emits bytecode directly. The explicit `.kn` selector
uses retained syntax and verified IR. Native commands use the separate restricted
module/data planner and x86-64 emitter. Generated applications run without the
VM. The native `.kn` file driver now reproduces native compiler generations;
see [native self-hosting](docs/native-selfhosting.md) for the bounded profile.

See [native compilation](docs/native-backend.md), [native memory](docs/native-memory.md),
and [native self-hosting gates](docs/native-selfhosting.md) for the current value
contract, process-owned arena, dependencies, and completion evidence.
