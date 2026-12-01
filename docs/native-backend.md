# Native Compilation

© Orbis Elite, Inc.

## Delivered boundary

Kelorin 0.13.0 delivers native value profile 3 for bounded multi-module programs.
The planner and emitter are authored in `.kn`; input is inspected, not executed
while compiling. Generated executables run without the Kelorin VM. Building still
uses the compiler host and system assembler/linker. Startup, loader, output and
termination interfaces remain operating-system dependencies.

| Target | Emission | Execution evidence |
| --- | --- | --- |
| `x86_64-linux` | Deterministic profile 3 | Current development-host acceptance |
| `x86_64-macos` | Deterministic profile 3 | 0.12.0 accepted by owner; 0.13.0 pending |
| Other targets | Explicit rejection | Not implemented by this backend |

## Commands and saved compiler compatibility

```sh
make engine
./build/kelorin native check examples/native/compiler/main.kn
./build/kelorin native build examples/native/compiler/main.kn -o build/native-frontend
./build/native-frontend
./build/kelorin native emit examples/native/modules/main.kn --target=x86_64-macos -o build/native-macos.s
./build/kelorin selfhost build compiler/selfhost -o build/compiler-current.kbc
./build/kelorin --compiler-bytecode=build/compiler-current.kbc native check examples/native/compiler/main.kn
```

Use unused output paths. `native check` captures, validates and emits assembly in
memory without publishing, linking or executing the source. `native build` requires
a matching supported host. `project native` resolves relative output inside the
selected project. `KELORIN_NATIVE_CC` names one linker/assembler executable, not
shell flags; arguments are passed without a shell. No C translation is used.

Rebuild saved compilers from 0.13.0. The report now requires `profile = 3` and an
`assembly_parts` list of text fragments. The host checks element types, NUL
exclusion and total bytes including inserted newlines. Profile-2 artifacts are
rejected without fallback. Bytecode format remains 4, but that header does not
version the compiler API. Saved compilers are trusted executable code.

## Modules, globals and functions

Relative `.kn` imports use isolated namespaces and explicit exports. Canonical
identity deduplicates diamonds and filesystem aliases; cycles and unreachable
nodes are rejected. Source files are captured individually, not transactionally.
The entry module has one unexported zero-argument `main`; dependencies cannot
have `main`. Top-level items are imports, functions and bindings, not executable
statements.

Globals initialize once in dependency order and then source order within each
module. Uninitialized declarations become unit; a read before initialization fails.
Exported globals can be read through aliases. Rebinding obeys `let`/`var` within
the defining module; mutable collection payloads preserve shared identity.

Helpers receive and return every implemented value kind. Bare return and
fallthrough produce unit. Arguments evaluate left to right; builtin dynamic type
validation follows argument evaluation. Locals may shadow function names as data;
calling non-function data remains unsupported. Import aliases and builtins cannot
be shadowed. Top-level **non-capturing** function values are supported (schedule
index boxes, indirect call table). Nested functions and capturing closures remain
fail-closed. See [concurrency-model.md](concurrency-model.md) for the planned
worker model that depends on non-capturing entries.

## Values and operations

| Kind | Supported operations |
| --- | --- |
| Integer | Checked signed 64-bit arithmetic, order, equality and print |
| Boolean | Conditions, short-circuit logic, equality, print and assert |
| Text | Unicode scalar indexing/slicing, concatenation, containment, joining, equality and print |
| Bytes | Construction, indexing/slicing, list/text conversion and content equality |
| List | Heterogeneous/nested values, index, append, set, pop and shared identity |
| Map | Text keys, heterogeneous/nested values, set, get/index, has, remove and ordered key snapshots |
| Result | Success/error creation, state and payload/code/message access, identity |
| Function | Non-capturing top-level function values, equality by schedule identity, indirect calls |
| Unit | Storage, transport, equality and `type_of` |

Local declarations still need initializers. Known local types retain their inferred
type; dynamically initialized locals and globals may hold other supported types.
Parameters are immutable. `let` prevents rebinding but does not freeze collections.
Cycles are allowed. Collections/results compare identity; text/bytes compare
contents. Different types fail equality, matching the VM.

`print` accepts integer, boolean and text. `length` accepts text, bytes, list and
map; `type_of` accepts all implemented kinds. Result accessors validate state.
`bytes_to_text` returns a structured UTF-8/NUL error. Arithmetic checks overflow,
zero divisors and the minimum integer divided/reduced modulo -1.

Supported builtins are `print`, `assert`, `length`, `type_of`, `text_slice`,
`text_contains`, `text_join`, `bytes`, `bytes_from_text`, `bytes_to_list`,
`bytes_slice`, `bytes_to_text`, `list_append`, `list_set`, `list_pop`, `map`,
`map_set`, `map_get`, `map_has`, `map_remove`, `map_keys`, `result_ok`,
`result_error`, `result_is_ok`, `result_value`, `result_code`, and `result_message`.

Bounded native file I/O, argument snapshots, canonical paths and staged fragment
publication are delivered; see [file services](native-files.md). Text splitting,
networking and concurrency remain unfinished. The bytecode runtime retains its
broader existing behavior. The explicit compiler profile raises only arena,
assembly and visit limits; see [native self-hosting](native-selfhosting.md).
Production frontend and bytecode-backend examples demonstrate individual native
components. The standalone file compiler lives in `compiler/native/main.kn` and
reproduces native compiler generations. See [memory](native-memory.md) and
[self-hosting](native-selfhosting.md).

## Resource limits

| Resource | Ceiling |
| --- | ---: |
| Modules, including entry | 32 |
| Source bytes per module / aggregate | 32,768 / 262,144 |
| Imports per module at discovery | 256 |
| Parser tokens / nodes per module | 8,192 / 4,096 |
| Parser grammar depth | 64 |
| Functions across the graph | 256 |
| Parameters per helper | 16 |
| Local slots per function, including parameter copies | 128 |
| Expression and statement traversal levels | 32 |
| Generated assembly bytes | 1,048,576 |
| Global bindings across the graph | 128 |
| Simultaneously active language calls | 128 |
| Runtime visit budget | 1,000,000 |
| Runtime arena | 67,108,864 bytes (64 MiB) |
| Text or bytes payload | 65,536 bytes |
| Elements per list / entries per map | 65,536 |

Source list literals retain the parser limit of 256 items; a list can grow at
runtime. Slots are assigned monotonically within a function. Leaving a block
does not reclaim a slot; each language function reserves a 1,024-byte local
frame. Arguments and external calls preserve 16-byte stack alignment.

The visit budget charges function entry, non-block statements, loop checks,
text-containment comparisons, and map-entry searches. It is not a machine
instruction counter, deadline guarantee, or the VM's instruction budget.
Compiler VM and transfer budgets can fail before a component ceiling. Ordinary
bytecode application budgets are unchanged. Large maps can exhaust search work
long before their entry ceiling because lookup is linear.

Arithmetic, assertions, bounds, missing keys, empty-list pops, invalid byte values,
allocation limits, and execution limits terminate with a diagnostic and status 1.
A write failure returned to the output routine exits with status 2; host signal
policies still apply. Runtime failures report statement sites (`module/line/column`); compilation
diagnostics retain available module paths and source positions.

## Publication and reproducibility

The host reserves a private staging directory on the destination filesystem,
synchronizes assembly, and invokes the assembler/linker. A hard-link operation
publishes the completed artifact without replacing an existing file, directory,
or symlink. Unsupported hard-link filesystems produce an error, with no weaker
copy fallback. Handled success and failure clean staging; process termination can
leave staging behind. Crash durability is not promised.

Assembly has a fixed file identity. Native builds disable the platform linker
identifier that would vary between identical builds. Repeated and relocated-source
builds must produce exact artifacts on the tested host. Identity across linker,
OS, or startup-library versions is not claimed. Bytecode output retains its
separate existing publication contract.

## Implementation ownership

| Source | Responsibility |
| --- | --- |
| `native_api.kn` | Validation, function scheduling, statement emission |
| `native_modules.kn` | Namespaces, exports, graph checks, module contexts |
| `native_expressions.kn` | Value checks, operations, calls, evaluation order |
| `native_support.kn` | Slots, labels, text constants, diagnostics, output bounds |
| `native_runtime.kn` | Scalar arithmetic support, output, failure routines |
| `native_data.kn` | Arena allocation, text, bytes, tagged lists |
| `native_values.kn` | Tagged values and checked dynamic operations |
| `native_results.kn` | Result states and UTF-8 decoding |
| `native_collections.kn` | Ordered key snapshots and bounded text joining |
| `native_maps.kn` | Text-keyed heterogeneous maps |
| `native_files.kn` | File services, canonical paths and process arguments |
| `compiler/native/main.kn` | Standalone native source discovery and assembly command |
| `compiler/rust/kelorin_compiler.rs` | Captured files, canonical discovery, compiler invocation |
| `compiler/rust/native.rs` | Host process launch and artifact publication |

The active bytecode compiler graph contains 26 `.kn` modules and reproduces
three identical generations. The separate native driver compiles and reproduces
itself; details and boundaries are in [native self-hosting](native-selfhosting.md).
See [acceptance](native-acceptance.md) and [building](building.md).
