# Compiler Generations

© Orbis Elite, Inc.

## Current distribution update

Version 0.13.0 has 26 active bytecode-compiler modules and native value profile 3.
The native `.kn` file driver and native compiler reproduction now execute on the
development host. System assembler/linker dependencies remain. Older
numbered distribution records below are historical. Current limits and evidence
are maintained in [native compilation](native-backend.md),
[acceptance](native-acceptance.md) and [completion gates](native-selfhosting.md).


## Delivered capability

Kelorin 0.13.0 can compile the 26 modules of its active Kelorin-authored compiler
into executable format-4 bytecode. That compiler builds a second generation,
which builds a third generation. Each adjacent pair must match byte for byte.
The resulting compiler can be saved, selected for source/project commands, and
used as the seed for another verified compiler build.

These commands reproduce the bytecode compiler core through the host driver and
VM. The separate [native compiler](native-selfhosting.md) now discovers source and
rebuilds itself without that VM after its seed exists. Neither path removes the
system loader, assembler/linker or OS dependencies. Generation equality alone does
not establish production readiness or performance superiority.

## Verify without creating an artifact

From the project root:

```sh
make engine
./build/kelorin selfhost verify compiler/selfhost
```

The command reports the module count and bytecode size, then requires both:

```text
Generation 2 matches generation 1 byte-for-byte.
Generation 3 matches generation 2 byte-for-byte.
```

It creates no compiler output file. A failed compilation, graph comparison,
bytecode load, or generation comparison returns a nonzero exit status.

## Build and use a saved compiler

Choose a destination that does not already exist:

```sh
./build/kelorin selfhost build compiler/selfhost -o build/kelorin-compiler.kbc
./build/kelorin --compiler-bytecode=build/kelorin-compiler.kbc check examples/compiler/main.kn
./build/kelorin --compiler-bytecode=build/kelorin-compiler.kbc run examples/compiler/main.kn
./build/kelorin --compiler-bytecode=build/kelorin-compiler.kbc project test examples/project
```

`selfhost build` verifies all three generations before creating its output. It
saves the third generation. Existing files, directories, and symlink destinations
are refused. Exclusive creation also protects against a destination appearing
after the initial existence check. A write failure can leave a partial new file;
atomic publication and durable storage are not promised.

To build another verified compiler using the saved compiler as its seed:

```sh
./build/kelorin --compiler-bytecode=build/kelorin-compiler.kbc selfhost build compiler/selfhost -o build/kelorin-compiler-rebuilt.kbc
cmp build/kelorin-compiler.kbc build/kelorin-compiler-rebuilt.kbc
```

For this comparison, keep source contents and canonical source paths unchanged.
The saved-seed path loads the compiler artifact directly. It does not invoke the
native frontend to rebuild embedded compiler components. Missing entry functions
or invalid compiler bytecode cause an error; there is no fallback to the seed.

The selector must precede the command. Its path is resolved before project
commands change the working directory. Source commands `check`, `run`, and
`compile`, project commands `check`, `run`, `test`, and `build`, and selfhost
commands `verify` and `build` use the selected compiler. `execute` runs an
application bytecode file directly; `init` creates a project and compiles nothing.

A compiler artifact is executable code. Select a compiler you intend to execute.
The host resource limits are not a filesystem or operating-system sandbox.

## Generation process

1. Select either the embedded compiler seed or an explicitly supplied artifact.
2. Read the entry `compiler_api.kn` and discover imports reported by the `.kn`
   parser. Canonical file identities deduplicate module aliases.
3. Capture each module's path, source bytes, symbolic imports, and resolved edges.
4. Lower, validate, link, and emit the first compiler generation using `.kn`.
5. Load the emitted bytecode through the ordinary validating loader.
6. Invoke the first generation on the captured source bytes to build generation 2.
   Require identical symbolic imports and exact byte equality with generation 1.
7. Invoke generation 2 on the same snapshot to build generation 3. Require exact
   byte equality again before accepting or saving the result.

Subsequent generations do not reread source files. The initial discovery still
reads files individually; it is not a transactional filesystem snapshot across
concurrent edits. Build from a stable source tree. Canonical paths are embedded
in bytecode metadata, so equal sources under different roots can produce
different bytes. No normalization hides differences during generation checks.

The 21 active modules are `compiler_api`, `capacity`, `diagnostics`, `lexer`,
`syntax`, `expressions`, `parser`, `ir`, `ir_schema`, `ir_verify`, `lowering`,
`link_graph`, `linker`, `bytecode`, `native_api`, `native_support`,
`native_expressions`, `native_runtime`, `native_modules`, `native_data`, and
`native_maps`, all under `compiler/selfhost/` as `.kn`.
Advisory semantic-analysis modules remain separately tested components; they do
not replace the language's current dynamic binding behavior.

## Capacity profiles

Ordinary component inspection and application execution retain their previous
limits. Generation operations select fixed expanded capacities in a fresh VM.
No user-supplied numeric budget is accepted, and selection does not persist into
the next invocation.

| Resource | Ordinary compiler | Compiler generation |
| --- | ---: | ---: |
| Source bytes per module | 16 KiB | 32 KiB |
| Aggregate source bytes | 64 KiB | 256 KiB |
| Modules | 16 | 32 |
| Tokens per module | 2,048 | 8,192 |
| Retained nodes per module | 512 | 4,096 |
| Recursive grammar entries | 32 | 64 |
| IR bodies per module | 32 | 128 |
| IR instructions per module | 512 | 8,192 |
| Linked instructions before final terminator | 2,048 | 32,768 |
| Linked functions | 256 | 1,024 |
| Executable bytecode | 64 KiB | 1 MiB |
| VM instructions per invocation | 1,000,000 | 50,000,000 |
| VM call depth | 128 | 256 |
| VM collection elements | 65,536 | 1,048,576 |
| Charged VM allocation budget | 128 MiB | 512 MiB |
| Transfer depth | 48 | 48 |
| Charged transfer nodes | 131,072 | 2,097,152 |
| Charged transfer bytes | 4 MiB | 64 MiB |

Path size remains 4,096 bytes. Text, parameter, import-per-module, operand-stack,
and IR-scope limits retain their existing contracts. The ordinary saved-compiler
selector uses ordinary source capacities; expanded capacity is selected by the
selfhost workflow. Resource ceilings interact, so a request can exhaust a VM or
transfer budget before reaching another ceiling. Charged allocation is not a
measurement or cap of total process resident memory.

`capacity.kn` defines the fixed component profile. `lower_compiler` and
`emit_compiler` select it for a generation request. Both still execute the same
lexer, parser, lowering, structural checks, control-flow verification, graph
validation, relocation, and bytecode emitter. No acceptance check is disabled to
allow the compiler source through.

## Acceptance evidence

`make test` includes `tests/compiler-generations.sh`. To repeat only the new
workflow suite, use `make test-selfhost`.

The 23 workflow checks on supported x86-64 hosts cover three-generation equality, saved-seed rebuilding,
source-free compiler use, emitted application execution, project workflows,
relative compiler paths, malformed/missing/nonregular artifacts, missing compiler
entry points, invalid source, and preservation of existing outputs and symlinks.
The native checks compare saved-compiler scalar and data emission for both
targets after source removal, execute the data example on the supported host,
and reject a missing native entry point without fallback. The execution check
is explicitly skipped on unsupported host architectures.
Temporary test artifacts are isolated and removed by the suite.

Native tests additionally verify expanded/default capacity isolation, finite
allocation budgets, retained transfer-depth rejection, reproduction from captured
bytes with no source file, and rejection of changed import graphs. All 30 native
tests pass on the development host. The retained 13 backend workloads, 29 compiler
workflow checks, 44 differential program/module scenarios, and 289 default-engine
reference comparisons pass as well.

The owner's October 21 screenshots at 14:54:56 through 14:56:04 establish
0.11.0 Mac acceptance; subsequent evidence accepts 0.12.0. The changed 0.13.0
native file/argument services and generations need a new target run.
Desktop icons, signing, editor integration, and other platforms retain separate
acceptance requirements.

## Next independence gates

Move host orchestration behind documented Kelorin APIs; establish runtime and
native-backend interfaces; extend workload capacity through profiling; improve
diagnostic compatibility and relocatable build identities; and add target-specific
artifact and installation tests. Retain a recoverable seed and provenance record.
Byte equality proves consistency for the tested snapshot, not absence of defects
or independence from the current VM and operating system.

## Native planning and snapshot validation in 0.12.0

Ten native modules participate in the 24-module compiler graph. Saved compilers
export `native_imports` and `native_graph`; profile-3 reports use validated
`assembly_parts`. Prior profile-2 artifacts are rejected; rebuild from current
source. Seven report checks cover shapes, versions and assembly byte limits.

`lower_snapshot` still verifies captured symbolic imports. Canonical discovery
and VM invocation remain host operations. Application native executables and
bytecode compiler generations are distinct from native compiler self-reproduction.
See [native compilation](native-backend.md) and [completion gates](native-selfhosting.md).
