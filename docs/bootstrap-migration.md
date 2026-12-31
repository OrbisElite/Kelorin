# Bootstrap Migration

© Orbis Elite, Inc.

## Delivered scope

Compiler 0.4.0 moves the active language engine from C to Rust. Source scanning,
parsing, module resolution, bytecode storage, execution, data operations, file
access, and local project commands are implemented in `compiler/rust/`. The
engine uses the Rust standard library and has no external crate dependencies.
`#![deny(unsafe_code)]` rejects unsafe blocks and declarations in this crate, except
in two files: `compiler/rust/host_wait.rs` calls `poll`, `socket`, and `connect`, and
`compiler/rust/host_tls.rs` calls the [TLS library of the host](tls.md).
This restriction does not assert that the host standard library, compiler,
linker, or operating system contains no unsafe implementation code.

The preceding compiler is preserved in `bootstrap/` for optional comparison.
Normal language commands neither load it nor invoke it. The portable source
preview renderer and native desktop adapters retain their existing host-language
implementations; they are separate from the language engine.

## Build and acceptance

A Rust compiler version 1.75 or newer and a host linker are required. Use a stable
toolchain appropriate for the host; validate updates before distributing builds.
The development environment verified 1.75.0 and 1.91.1. Owner screenshots additionally confirm 0.4.0 acceptance with Rust/Cargo 1.98.1
on the Intel Mac running macOS 12.7.6. That historical target result does not
constitute target acceptance for the new 0.8.0 source distribution.

```sh
rustc --version
make engine
./build/kelorin --version
make test
make test-reference
```

`make engine` builds the Rust compiler and its `kelorinc` command alias. `make`
also builds the portable C preview renderer. Full tests require a C11 compiler,
a make-compatible utility, and the existing POSIX test tools. The C reference is
built only by `make test-reference` or an explicit reference target.

Cargo is optional for the direct build. A dependency-free locked build is also
available after installing the host Rust toolchain:

```sh
cargo build --offline --locked --release --target-dir build/cargo
cargo test --offline --locked --target-dir build/cargo
```

Offline describes the project build after the compiler and standard library have
been installed. Initial toolchain installation may require a download.

## Compatibility

The source language, built-in names, `.kn` extension, local project descriptor
format 1, and bytecode format 4 are preserved. Successful corpus compilations are
compared byte-for-byte with the reference. Cross-execution tests check bytecode
produced by each engine in the other engine. Existing files remain protected by
exclusive output creation.

This is a development compatibility claim over the tested corpus, not a proof
that every possible input behaves identically. Host operating-system error text
may differ. The Rust integer decoder rejects noncanonical manually authored
integer strings that the earlier native conversion function may have accepted.
Compiler 0.3.0 introduced APIs that older format-4 runtimes do not implement;
the bytecode header still does not encode the minimum runtime API version.

## Ownership and limits

Environments, closures, mutable collections, and result envelopes are retained
in per-run arenas and refer to each other by validated indices. Cyclic values do
not create reference-count cycles or recursively destroy nested object graphs.
Immutable text and byte buffers use shared owned allocations. File handles use
scoped ownership so ordinary returns and error propagation close them.

Application execution uses a tracing mark-and-sweep collector
(`compiler/rust/collector.rs`). It runs between instructions, reclaims unreachable
environments, closures, lists, maps and results, including cycles, and replaces
the ledger with measured live storage. The default application ledger is 1 GiB of
live accounted storage. Source loading and embedded compiler requests keep their
separate cumulative budgets without collection. The ledger is not a hard
process-RSS cap: vector capacity, allocator metadata, thread stack, program
storage, and host I/O overhead also consume memory. Budget accounting differs
from the C reference, so the exact point of resource exhaustion can differ.
System allocation failure is not promised to be recoverable.

Other retained limits include 4 MiB per source file, 64 modules, 65,536
instructions, 16,384 constants, 1,024 functions, 64 parameters, 256 list-literal
items, 64 KiB per text literal or constant, 8,192 operand stack values, and 2,048
active application calls. Application values may hold 64 MiB of text or bytes and
16,777,216 list or map entries; files up to 64 MiB can be read and written.
Applications have no instruction ceiling by default. Hosts can impose limits per
process:

| Environment variable | Effect |
| --- | --- |
| `KELORIN_STEP_LIMIT` | Stop after this many VM instructions or native visits |
| `KELORIN_MEMORY_LIMIT_MIB` | Replace the 1,024 MiB limit on VM live storage or native heap blocks |

Both apply to the VM and to native applications, and require a positive integer;
any other value is an error, not a fallback. Native compiler executables ignore
both. See [native memory](native-memory.md) for how the native limit is counted.
Embedded compiler requests retain 128 calls, one million instructions, 64 KiB
text and 65,536 collection elements, or their separate generation profile. Native string and collection operations are not
individually instruction-metered.
The command executes in a worker with a requested 16 MiB stack to accommodate the
bounded recursive frontend and runtime on supported hosts.

## File behavior

Source, bytecode, and runtime file reads accept bounded regular files, check
metadata before and after open, and
reject size changes detected during reading. They do not guarantee a snapshot
against same-size concurrent changes. On the explicitly implemented Unix targets,
nonblocking open prevents a raced FIFO path from blocking the read. Native
platform acceptance remains necessary; a desktop adapter's presence does not
establish support for its entire operating system.

Writes use exclusive creation, preserve existing destinations, and return
operation errors for failed writes. A partial newly created file may remain on
failure. No overwrite, atomic replacement, durable-storage guarantee, or
filesystem sandbox is supplied. Standard-library handle destruction closes files;
a delayed close-only error is not separately observable through this interface.

## What this migration does not establish

The language remains dynamically checked and uses its own bytecode VM. Migrating
the implementation does not introduce a Kelorin borrow checker, static type
system, native machine-code backend, WebAssembly backend, LSP, debugger, package
registry, or universal source-file icons. Those deliverables have independent
contracts and acceptance gates in `docs/self-hosting.md`.

Owner-supplied screenshots dated 2026-09-28 confirm the 0.6.0 target Mac
acceptance sequence. The 0.7.0 target run stopped at an IR test-adapter path mismatch. Distribution
0.7.1 corrects matching through directory aliases and requires a new target run.


The owner's 2026-09-29 screenshots confirm full 0.7.1 target acceptance.
Distribution 0.8.0 adds the [selectable Kelorin compiler](kelorin-compiler.md)
while retaining the default bootstrap and runtime. Its target retest subsequently
passed in the September 29 owner screenshots.

## Compiler generations in 0.9.0

The bytecode compiler core now reproduces itself across three exact generations.
Saved compiler selection bypasses rebuilding the embedded seed. The host driver
and VM remain required. Ordinary application limits stay unchanged; generation
requests use the finite, isolated profile documented in
[compiler generations](compiler-generations.md). The current strict Make and
reference suites passed with Rust 1.75.0. The owner's 0.8.0 Mac acceptance is
confirmed; October 20 screenshots subsequently confirm 0.9.0 acceptance.

## Native scalar work in 0.10.0

The full Make acceptance suite passes with Rust 1.75.0 and 1.99.1 on Linux
x86-64. The release pin is 1.99.1; the minimum supported bootstrap remains 1.75.
Strict warnings and overflow checking stay enabled. No external crates were added.
The reference suite passes with 289 exact corpus compilations.

Four `.kn` modules add native scalar planning, emission, and runtime support.
Snapshot import reproduction validation also moves behind a `.kn` API. The
native host boundary retains filesystem operations, process launch, and atomic
publication. This does not remove the compiler VM or system assembler/linker.
Actual 0.10.0 Mac acceptance subsequently passed in the owner's October 21
screenshots. See [native acceptance](native-acceptance.md) for current evidence.

## Distribution 0.11.0 verification

Full Make acceptance passed with Rust 1.75.0 and pinned 1.99.1. The reference suite
passed with 1.99.1, retaining 289 exact corpus compilations. Native profile 2 adds
24 module and 33 data checks to the retained 67 checks. All 21 compiler modules
reproduce three exact bytecode generations; 23 generation workflows pass on the
supported x86-64 development host. The active engine still has no external crates.

The owner accepted 0.10.0 on the Intel Mac with Rust 1.99.1, including actual
native execution. This 0.11.0 package requires a new target run. Its generated
programs run without the VM; compilation still depends on the host VM, and full
native compiler self-hosting remains unfinished. Retain the bootstrap and the
reference for recovery and independent behavior comparisons.

## Distribution 0.12.0 verification

Current full Make and reference testing uses the supported minimum 1.75.0.
The 1.99.1 pin remains; a fresh run with that unavailable toolchain is not claimed.
The owner accepted 0.11.0 on the Intel Mac in the October 21 screenshots from
14:54:56 through 14:56:04. The changed 0.12.0 backend requires a new target run.


## Distribution 0.13.0 boundary

The owner's 0.12.0 Intel Mac acceptance is historical evidence. Current 0.13.0
checks are recorded in `native-acceptance.md`; a new pinned-toolchain and Mac run
remains required. The Rust pin is retained at 1.99.1 rather than advanced without
acceptance. No claim of the newest globally available version is made.

A `.kn` native compiler driver now reproduces native executables after an initial
seed build. Source discovery, file reads, fragment publication, native planning and
assembly emission then run without the bootstrap VM. System assemblers/linkers,
loader and ABI services remain dependencies. The bootstrap engine and optional C
reference remain useful for recovery and differential acceptance; deleting them
would remove existing evidence and recovery paths. This archive ships no Python.
