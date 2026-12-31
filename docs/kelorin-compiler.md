# Kelorin-authored compiler

© Orbis Elite, Inc.

## Current distribution update

Version 0.13.0 has 32 active bytecode-compiler modules and native value profile 3.
The native `.kn` file driver and native compiler reproduction now execute on the
development host. System assembler/linker dependencies remain. Older
numbered distribution records below are historical. Current limits and evidence
are maintained in [native compilation](native-backend.md),
[acceptance](native-acceptance.md) and [completion gates](native-selfhosting.md).


## Delivered contract

Distribution 0.8.0 introduced an explicitly selected compiler path. Its lexer, retained
parser, IR lowering, graph validation, module relocation, and format-4 byte
emission are implemented in `.kn`. The host resolves and reads files, invokes
these components in the existing VM, validates their returned bytecode, and
performs requested execution or output.

The bootstrap remains the default. This new path is a bounded development
compiler for supported programs. Distribution 0.9.0 adds verified compiler
generations through a separate capacity profile. Distribution 0.13.0 extends the
separate [native backend](native-backend.md) with modules and bounded data. Building the
executable still requires the host toolchain. No global production-readiness or
performance superiority claim follows from these tests.

## Commands

Place the selector before the command:

```sh
./build/kelorin --compiler=kelorin check examples/compiler/main.kn
./build/kelorin --compiler=kelorin run examples/compiler/main.kn
./build/kelorin --compiler=kelorin compile examples/compiler/main.kn -o build/example.kbc
./build/kelorin execute build/example.kbc
```

Choose an unused output destination. Compilation uses exclusive creation;
existing files and symbolic-link destinations are rejected. `check` performs
compilation and bytecode validation without executing the target or writing
output. Dynamic errors can still occur when a checked program is run.

Project commands also accept the selector:

```sh
./build/kelorin --compiler=kelorin project check examples/project
./build/kelorin --compiler=kelorin project run examples/project
./build/kelorin --compiler=kelorin project test examples/project
./build/kelorin --compiler=kelorin project build examples/project -o /absolute/new/output.kbc
```

Project commands use the selected project as the working directory. Independently
executed bytecode uses the caller's working directory, which matters for relative
data files. The selector has no effect on bytecode execution or project creation.

The example prints these three lines:

```text
Kelorin-authored compilation
Hello, 世界
3
```

## Compilation flow

1. Resolve the entry file to a canonical identity and read a bounded UTF-8 source
   snapshot using the existing regular-file and nonblocking-open checks.
2. Invoke `compiler_api.lower(source, path)`. The `.kn` lexer and parser retain
   syntax; lowering constructs and verifies independent instruction bodies.
3. Read the symbolic import list returned by the component. Resolve names relative
   to the physical importing file, deduplicate canonical identities, and collect
   source snapshots in deterministic breadth-first discovery order.
4. Pass module candidates and matching resolved-edge rows to
   `compiler_api.emit(modules, edges)`.
5. The `.kn` validator checks module shapes and aggregate capacity before expensive
   flow verification. It reverifies all accepted IR, validates edges and identities,
   and rejects import cycles and modules unreachable from entry.
6. The `.kn` linker constructs constant, module, function, and instruction tables.
   The emitter calculates exact output size, then emits little-endian format-4 bytes.
7. The existing bytecode reader validates the entire returned buffer. Only then
   may the host create output or execute the program.

Target source remains data during compilation: its expressions, file operations,
initializers, and `main` are never evaluated. Discovery does read imported source
files. Imports may traverse parent directories, consistent with the language;
this compiler is not a filesystem sandbox.

## Ownership and dependencies

| Component | Implementation | Responsibility |
| --- | --- | --- |
| Lexer, parser, lowering | `compiler/selfhost/*.kn` | Syntax, source spans, verified IR |
| `link_graph.kn` | Kelorin | Shapes, identities, edges, cycles, reachability, capacity |
| `linker.kn` | Kelorin | Constant interning, layout, module/function/branch relocation |
| `bytecode.kn` | Kelorin | Output preflight and exact binary emission |
| `compiler_api.kn` | Kelorin | Plain-data component entry points |
| `kelorin_compiler.rs` | Bootstrap host | Filesystem identity, source reads, discovery, orchestration |
| `compiler_bridge.rs` | Bootstrap host | Bounded copies across independent VM arenas |
| Embedded-source loader | Bootstrap frontend | Build trusted compiler components in memory |
| Bytecode reader and VM | Existing runtime | Validate emitted bytes and execute programs |

Compiler component sources are embedded in the executable at build time. A copied
binary does not require sibling source files. The bundle's own imports resolve
only against its fixed source inventory, without filesystem fallback. User imports
use filesystem resolution. The bundle is compiled once per process and cached;
that compilation still uses the bootstrap frontend.

The semantic inspection API remains advisory. The selected compiler preserves
name-based runtime lookup, late captures, and branch-dependent bindings. It does
not claim a new static type system or replace runtime error checks.

## Component interfaces

`linker.build(modules, edges)` returns a language result. Input comprises schema-1
IR modules and an equally sized list of resolved-edge rows. Module zero is entry.
Each row has exactly one integer module index for each symbolic import, in that
module's import-list order. Direct API callers must supply correct physical
identities and resolutions. The CLI host enforces this relationship for files.

The successful value contains:

| Program field | Record shape |
| --- | --- |
| `constants` | UTF-8 text values in deterministic first-use order |
| `modules` | `[path_constant, initializer_entry]` |
| `functions` | `[name_constant, parameter_constants, entry]` |
| `code` | `[opcode, operand, line, column, module_index]` |

The linker does not mutate input modules or edges. Every call revalidates current
data; caller-supplied success flags never bypass checking.

`bytecode.encode(modules, edges)` invokes the linker and returns immutable bytes
inside a language result. It does not accept arbitrary program maps as trusted
executable input. `compiler_api.emit` adapts this into a plain map with `ok` and
`bytes` on success, or `ok`, `code`, and `message` on failure. These are API field
descriptions, not new source literal syntax.

## Layout and binary format

Body zero initializes its module. Independent function bodies follow in retained
declaration order, while creation instructions remain in their original lexical
environments. Local branches become body base plus target index. Function operands
use the local-to-global function table; import operands use the resolved edge row.
An unreachable final halt satisfies the format-4 container boundary.

| Field | Encoding |
| --- | --- |
| Magic | Eight bytes: `KELBC004` |
| Constants | Count; then byte length and UTF-8 payload for each constant |
| Modules | Count; then path constant index and initializer entry |
| Functions | Count; then name index, arity, entry, and parameter indices |
| Instructions | Count; then opcode, operand, line, column, and module index |
| Numeric metadata | Unsigned 32-bit little-endian |

The bytecode reader validates emitted buffers before use. Tests require loading
and saving each candidate to reproduce exactly the emitted bytes. The new body
layout differs from the bootstrap's interleaved layout: cross-frontend binary
identity is not expected. Differential execution checks observable behavior.

Repeated compilation through one frontend at the same canonical source paths
must be byte-identical. Absolute paths remain in metadata, so relocating a checkout
can change bytes. Runtime error messages are compared; exact diagnostic-location
parity remains pending because retained-node spans may precede operator locations.

## Resource ceilings

| Resource | Ceiling |
| --- | --- |
| Source per module | 64 KiB UTF-8 |
| Aggregate source | 1 MiB UTF-8 |
| Modules | 64 including entry |
| Canonical path | 4,096 UTF-8 bytes |
| Per-module parser | 16,384 tokens, 8,192 nodes, 64 grammar entries |
| Per-module IR | 256 bodies, 16,384 instructions; existing stack/scope limits apply |
| Linked instructions | 65,536 before container terminator |
| Linked functions | 2,048 |
| Executable output | 2 MiB |
| Data transfer | 48 levels, 2,097,152 charged nodes, 64 MiB charged data per direction |
| VM invocation | 100,000,000 steps and 512 MiB accounted allocation |
| Compiler VM text | 1 MiB, so a module just over 64 KiB can be rejected |

These are ceilings, not guarantees that every input below one ceiling completes.
Combined parsing, validation, linking, and emission can exhaust another budget
first. Lowering each module and final emission use separate VM invocations.
No target-program runtime budget was raised.

Transfer copies plain data and does not preserve mutable alias identities across
arenas. Closures, module values, builtins, and result-arena IDs cannot cross this
boundary. Cycles terminate at the depth limit. Each file is read with the existing
consistency checks, but a multi-file build is not an atomic filesystem snapshot
when sources change concurrently.

## Diagnostics and output guarantees

| Code or boundary | Meaning |
| --- | --- |
| Parser and `ir_*` codes | Source or IR validation failure |
| `link_shape` | Incorrect top-level modules/edges type |
| `link_limit` | Empty/oversized graph or mismatched edge-row count |
| `link_identity` | Empty, oversized, or duplicate module identity |
| `link_edges` | Missing or extra import edges |
| `link_target` | Wrong edge type or out-of-range module index |
| `link_cycle` | Direct or indirect cycle |
| `link_unreachable` | Disconnected supplied module |
| `link_capacity` | Aggregate instruction or function limit |
| `bytecode_limit` | Output exceeds 1 MiB |
| Host input checks | Resolution, file type, encoding, or source/path limits |
| Transfer checks | Non-data value or exceeded depth, nodes, or charged bytes |

No output is created on parsing, discovery, graph, emission, or bytecode-load
failure. Existing destinations are preserved. A failed write after creation may
leave a partial new file, matching the existing output contract; atomic publication
and durable-write guarantees remain future work.

## Acceptance and remaining gates

The 44 native differential program/module scenarios on Unix hosts now also run
the selected compiler: 24 successful programs, 15 runtime failures, and five
module/alias arrangements. Candidate bytes undergo exact load/save checks.
Thirteen `.kn` backend workloads cover shapes, identities, edges, cycles, mutation,
serialization, and limits. Twenty-nine CLI checks cover source/project workflows,
aliases, inert compilation, invalid files, graph/source ceilings, source-free
execution, copied binaries, Unicode paths, and preserved destinations.

The owner's five screenshots dated 2026-09-29 at 20:06 through 20:07 confirm
0.8.0 target acceptance. October 20 screenshots establish 0.9.0, and October 21
screenshots establish 0.10.0 including native execution. A fresh run is required
for 0.13.0. The owner also accepted 0.11.0 and 0.12.0. Desktop previews,
editor icons, and browser galleries remain separate acceptance areas.

[Compiler generations](compiler-generations.md) documents the delivered expanded
profile, three-generation equality, saved artifacts, and direct saved-seed use.
The limits above describe ordinary compilation. Complete independence still
requires a separately specified runtime, platform boundary, and distribution
strategy.

## Native value profile 3

The separate [native backend](native-backend.md) implements heterogeneous data,
globals, results and data-valued functions. The 25-module compiler reproduces
bytecode through the host VM. A separate native `.kn` driver now reproduces native
compiler generations; see [native self-hosting](native-selfhosting.md).
