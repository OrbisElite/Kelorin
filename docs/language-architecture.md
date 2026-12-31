# Language Architecture

© Orbis Elite, Inc.

## Current distribution update

Version 0.13.0 has 32 active bytecode-compiler modules and native value profile 3.
The native `.kn` file driver and native compiler reproduction now execute on the
development host. System assembler/linker dependencies remain. Older
numbered distribution records below are historical. Current limits and evidence
are maintained in [native compilation](native-backend.md),
[acceptance](native-acceptance.md) and [completion gates](native-selfhosting.md).


Kelorin is an independent, general-purpose language. Its long-term scope includes
command-line programs, services, applications, and web-related tooling. These are
target domains, not claims that every required facility is currently implemented.

## Default bootstrap pipeline

1. Source loading validates encoding and size before compilation.
2. The lexer in `compiler/rust/frontend.rs` recognizes tokens and source locations.
3. The parser in the same file checks grammatical structure and emits instructions.
4. The compiler produces Kelorin bytecode. The current frontend emits instructions
   directly; it does not construct a separate retained abstract syntax tree.
5. `compiler/rust/runtime.rs` executes instructions, maintains scopes, and checks runtime errors.
6. Built-in functions provide a small documented starting library surface.

A compiler can target bytecode without emitting native machine instructions.
An interpreter or virtual machine does not have to execute source one line at a
time. The current design should be described by its actual implementation.

## Next language work

Modules now use relative imports, explicit exports, isolated runtime environments,
and one-time initialization. The frontend compiles the dependency graph into one
program, rejects cycles, and attaches module identity to every instruction.
See [modules](modules.md) for the implemented contract and limits.

Lists, maps, indexing, and text operations are implemented in `compiler/rust/data.rs`.
Reusable algorithms are written in `library/*.kn`. See `collections.md`.

Bounded file I/O, result values, immutable bytes, and local project commands
are implemented. Bounded native module and data code generation is delivered separately. Tasks and
network waiting are specified in `concurrency.md`. Package distribution, and broader native language coverage
each need separate contracts and acceptance evidence. Broad
usefulness comes from interoperable, tested facilities rather than an unsupported
claim that one release solves every software problem.

## Bootstrap and ownership

The active engine uses Rust and its standard library, with no external crates.
The preceding C implementation is a test reference under `bootstrap/`. The
Kelorin-authored lexer and retained parser in `compiler/selfhost/` are separately
tested components. Their schema and limits are in [syntax-parser.md](syntax-parser.md).
See `bootstrap-migration.md` and `self-hosting.md`. The retained AST is delivered;
a general static type checker and LSP remain future work.

## Selected language-authored pipelines

`--compiler=kelorin` selects the `.kn` lexer, retained parser, verified IR lowering,
module graph validation, relocation, and bytecode emitter. The Rust host performs
filesystem discovery and VM execution. A saved compiler artifact can replace the
embedded seed and reproduce the captured compiler graph through three identical
bytecode generations.

`native check`, `native build`, and `native emit` select the `.kn` module/data planner and x86-64 emitter.
This path uses retained syntax directly and its own restricted type and scope
validation. It does not claim that the general bytecode IR is already a portable
native IR. The host assembles and links the emitted text. Native executables use
the operating-system ABI rather than the Kelorin VM. The complete contract,
limits, and target evidence are in [native-backend.md](native-backend.md).

Native profile 3 captures a relative module graph, validates exports, initializes
globals and uses tagged values at dynamic boundaries. Production compiler
components run natively. No bytecode fallback disguises unsupported constructs.
See [native memory](native-memory.md) for lifetime, aliasing and failure behavior.
