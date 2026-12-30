# Native Compiler Self-Hosting

© Orbis Elite, Inc.

## Delivered in 0.13.0

Kelorin now has a native file-compilation command authored in `.kn`:
`compiler/native/main.kn`. It discovers and validates relative source modules,
invokes the production native planner and emitter, and publishes deterministic
assembly. A bootstrap-created executable rebuilds this same compiler, after which
native generations repeat the build without the bootstrap VM. The system assembler
and linker still turn assembly into executables.

This is a bounded native self-hosting milestone. It does not mean that every
repository file, system service, supported language feature, or build dependency
has become Kelorin. The bytecode engine, initial seed, preview adapters and optional
reference retain their documented implementation languages. Keep a verified seed.

## Work package completion

| Workstream | Implementation | Evidence |
| --- | --- | --- |
| Compiler memory | Recycled uncaptured lexical scopes, shared text constants, cached keyword/signature tables and interned native literals | Bounded-loop, closure lifetime and failure-recovery unit tests; full compiler graph builds |
| Native host services | Regular-file reads, staged no-replace writes, fragment output, canonical paths and argument snapshots | Boundary, Unicode, concurrency and injected-failure acceptance |
| Native compiler | Source graph discovery and native assembly output in `.kn` | Three consecutive native rebuilds, exact assembly/executable comparisons, fresh-seed recovery and application output parity |

## Bootstrap once

From the project root, select a destination that does not already exist:

```sh
make engine
./build/kelorin selfhost native compiler/native/main.kn -o build/kelorin-native
```

`selfhost native` explicitly selects the measured compiler runtime profile. It
uses the existing bootstrap host to compile `.kn` and invokes the system assembler
and linker. This command does not replace the ordinary application profile.

## Compile with the native executable

On the supported Intel Mac target:

```sh
./build/kelorin-native examples/native/main.kn build/application.s x86_64-macos
cc -arch x86_64 -Wl,-no_uuid build/application.s -o build/application
./build/application
```

On the supported Linux x86-64 target:

```sh
./build/kelorin-native examples/native/main.kn build/application.s x86_64-linux
cc -Wl,--build-id=none build/application.s -o build/application
./build/application
```

Assembly publication preserves existing destinations. The external `cc` command
can overwrite its output; use a fresh path for every command above. Neither command
registers file icons, installs an editor extension or updates an installed copy.

## Rebuild the compiler

```sh
./build/kelorin-native compiler/native/main.kn build/compiler-next.s x86_64-linux --compiler
cc -Wl,--build-id=none build/compiler-next.s -o build/compiler-next
./build/compiler-next compiler/native/main.kn build/compiler-third.s x86_64-linux --compiler
```

Use `x86_64-macos` and the Mac linker flags on that target. `--compiler` selects
capacity for the generated executable; it is explicit and cannot bypass source,
value, graph or output validation. The driver accepts source, new assembly path,
target, and this optional flag. With no arguments it prints usage. It writes
assembly, not a linked executable, and does not offer a general package manager,
bytecode runner or incremental daemon.

## Capacity contract

| Resource | Ordinary native application | Explicit native compiler |
| --- | --- | --- |
| Assembly output | 1 MiB | 8 MiB |
| Heap blocks in use | 1 GiB, or `KELORIN_MEMORY_LIMIT_MIB` | 1 GiB |
| Runtime visits | Unlimited, or `KELORIN_STEP_LIMIT` | 50,000,000 |
| Modules / functions / globals | 32 / 1,024 / 128 | Same |
| Source per module / total | 32 KiB / 512 KiB | Same |
| Active calls / local slots | 2,048 / 128 | Same |
| Text or bytes / collection entries | 64 MiB / 16,777,216 | Same |

`--service` selects the ordinary column with a 2 MiB assembly ceiling. Every
executable contains the collector described in [native memory](native-memory.md).
A compiler collects only after 128 MiB of new storage, so small compilations
finish without collecting. The visit counter is not elapsed time or an
instruction counter. The bootstrap allocation ledger releases uncaptured binding storage but
still includes cumulative work; it is neither live heap size nor process RSS.

## Compiler workload observation

Before the collector was added, one Linux self-rebuild used **291,791,744 arena bytes** and **33,319,559
runtime visits**, producing **1,119,737 assembly bytes**. These values explain why
the explicit compiler profile differs from application defaults. They are not a
promise for larger projects. The observation was made using scratch-only assembly
instrumentation; production code has no measurement hooks. Method, host and limits
are recorded in `benchmarks/native-compiler.json` at the repository root. The
historical scalar benchmark is a different workload and is not updated by this run.

## Reproduction boundary

`tests/native-generations.sh` builds a seed, executes three native rebuilds, compares
all consecutive assembly and executable generations, and recovers from another
bootstrap seed. Linker invocations use the same output basename to avoid differences
from target signing identifiers. Canonical source paths, source bytes, target,
linker and host libraries must remain fixed. Equality across different directories,
platforms, toolchain versions or startup libraries is not claimed.

The suite moves the copied compiler source tree before the resulting executable
compiles four application/component examples. Their output is compared with VM
execution. Both assembly targets are compared with the host-driven emitter. Invalid
source, unsupported targets, import cycles and existing output remain rejection
cases. A saved native compiler must be treated as trusted executable code.

## Remaining release gates

The current execution evidence is Linux x86-64. Current Intel Mac execution and
pinned-toolchain acceptance must be collected separately; prior 0.12.0 evidence
does not certify changed 0.13.0 services. Other architectures and platforms are
unsupported by this native emitter. Native closures, first-class functions,
parallel execution and broader library facilities remain future work.

Source files are read individually, not as a transactional multi-file snapshot.
Canonicalization does not create a filesystem sandbox. Diagnostics print the first
reported location/code/message and use an assertion failure for nonzero termination;
structured CLI diagnostics remain a next development gate. Native runtime errors
now cite statement sites (`module/line/column`). See [file services](native-files.md), [acceptance](native-acceptance.md)
and [release readiness](release-readiness.md).
