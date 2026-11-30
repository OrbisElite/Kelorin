# Self-Hosting Development Contract

© Orbis Elite, Inc.

## Current distribution update

Version 0.13.0 has 25 active bytecode-compiler modules and native value profile 3.
The native `.kn` file driver and native compiler reproduction now execute on the
development host. System assembler/linker dependencies remain. Older
numbered distribution records below are historical. Current limits and evidence
are maintained in [native compilation](native-backend.md),
[acceptance](native-acceptance.md) and [completion gates](native-selfhosting.md).


## Objective

Kelorin is an independent, general-purpose language for the global developer
ecosystem. Orbis Elite, Inc. creates and stewards its specification, compiler,
standard library, and identity. The long-term objective is a compiler and core
development tools implemented in Kelorin, with every remaining host dependency
explicitly identified and justified.

Self-hosting means that a compiler written in Kelorin can build a subsequent
compiler written in Kelorin. It does not, by itself, remove dependencies on a
linker, an external backend, an operating system, or hardware. A claim of a fully
Kelorin-authored toolchain must state whether it includes the backend, runtime,
linker, packaging tools, and platform adapters.

## Executable foundation in this delivery

Distribution 0.13.0 provides Kelorin-authored verified IR and lowering, a semantic model, lexer, retained syntax parser,
node storage, structured diagnostics, integer-range checking, and bounded
module-item recovery in `compiler/selfhost/`. The [semantic contract](semantic-analysis.md) covers scopes, name candidates,
captures, advisory findings, and caller-supplied module interfaces.
The compatible lexical result API
is preserved. The bootstrap remains the default; `--compiler=kelorin` selects the .kn
parser, lowering, linker, and emitter for supported source/project workflows.

The [syntax contract](syntax-parser.md) documents every public field, node kind,
source-coordinate convention, diagnostic code, resource ceiling, and limitation.
Ten isolated workloads check source/bytecode execution, structure, diagnostics,
recovery, and bounds. Native tests compare acceptance against the bootstrap on
109 cases and verify that parsing neither resolves imports nor executes input.

```sh
./build/kelorin project test compiler/selfhost
./build/kelorin run examples/syntax/main.kn
./build/kelorin run examples/semantics/main.kn
./build/kelorin run examples/ir/main.kn
make test
```

Ordinary syntax inspection retains 16 KiB, 2,048 tokens, 512 nodes, and 32
recursive grammar entries; VM budgets can fail earlier. The separate compiler
profile supports the active compiler source graph. Three successive compiler
generations match exactly, and a saved generation can build another verified
compiler. See [compiler generations](compiler-generations.md) for commands,
capacity, snapshot semantics, and the host/runtime boundary.
The delivered [IR and lowering](intermediate-representation.md) preserve dynamic
environments and are exercised through an independent test adapter and the
[selectable compiler](kelorin-compiler.md). The delivered semantic inspection model
is conservative and does not replace runtime lookup. Twenty additional isolated
semantic workloads and three native semantic tests protect this boundary.

## Required work and completion gates

| Component | Required work | Acceptance gate |
| --- | --- | --- |
| Language contract | Specify type behavior, object lifetime, errors, numeric rules, modules, and compatibility | Versioned specification with positive and negative conformance cases |
| Shared syntax model | Delivered bounded schema-1 tree and byte spans; extend capacity and trivia support through measured work | Preserve structural goldens, diagnostics, recovery and bounded acceptance |
| Semantic analysis | Delivered bounded scopes, name candidates, captures, and interfaces; extend flow proofs deliberately | Correct binding resolution and documented migration for changed semantics |
| Kelorin frontend | Extend the delivered `.kn` lexer/parser/semantic model with validated lowering | Differential results against the trusted bootstrap across the full corpus |
| Intermediate representation | Delivered bounded instruction IR, lowering, verifier, and inspection serialization; integrated bounded .kn linking and emission delivered | Deterministic serialization and verifier rejecting malformed graphs |
| Native backend | Extend the delivered module/data emitter to heterogeneous values, data-valued signatures, globals, host services, and native compiler builds | Correct executable output, ABI, debug data, limits, and per-target tests |
| Web target | Define memory, imports, browser bindings, and runtime support | Browser execution and cross-target behavioral tests; no assumed UI framework |
| Standard library | Grow `.kn` algorithms, streaming I/O, resources, networking, and concurrency | API contracts, failure handling, and realistic workload tests |
| Developer tools | Formatter, diagnostics, language server, navigation, completion, and debugger support | Protocol and editor-client acceptance; shared analysis without executing user source |
| Packages | Dependency resolution, lock format, offline cache, integrity, and registry policy | Reproducible builds and failure-safe installation and update behavior |
| Distribution | Signed artifacts, supported targets, installers, rollback, and update policy | Clean-machine install, upgrade, removal, and recovery tests |
| Recognition | Editor icons, native preview adapters, and language-detection submissions | Actual acceptance in each target tool and operating system |

The command name remains `kelorin`. Existing local project commands are delivered;
future commands must not be advertised as runnable until implemented.

## Bootstrap verification sequence

1. Build the trusted bootstrap and run the complete language suite.
2. Use it to compile the Kelorin-authored compiler source into a candidate compiler.
3. Use the candidate to compile the same compiler source again.
4. Repeat the build and compare exact artifacts at fixed canonical paths, diagnostics, and behavior.
5. Build representative projects with each compiler generation and compare their
   observable results, failure behavior, and target compatibility.
6. Retain the bootstrap source, compiler provenance, toolchain versions, and recovery
   instructions even after it leaves the ordinary development path.

Matching output does not alone prove compiler correctness or absence of a
compromised bootstrap. Independent implementation comparisons and provenance
review remain useful. Do not delete the only recoverable compiler to claim
independence.

## Dependency policy

The active bootstrap currently uses Rust's standard library without external
crates. A future external code-generation backend is an explicit dependency,
even when the Kelorin frontend is self-hosted. Keep backend boundaries
separate so the language specification does not depend on a particular provider.
Required third-party notices must remain intact when external components are
actually redistributed. Authorship of Kelorin's original code remains distinct
from authorship of tools used to build it.

## Quality policy

Advance through demonstrated behavior, not file-extension percentages. Measure
correctness, compilation time, runtime performance, memory use, diagnostics,
portability, and developer usability on documented workloads. Include fuzzing,
regression tests, resource-exhaustion tests, and release compatibility gates.
Neither implementation language choice nor self-hosting proves superiority over
other languages, absence of defects, or production readiness.

## Current native independence boundary

The 25-module bytecode compiler reproduces itself through the host VM. The separate
native `.kn` driver now discovers file graphs and emits assembly without the VM
after its initial seed exists. Native compiler generations reproduce byte-for-byte
under fixed source paths, target and linker conditions. System assembly, linking,
startup and OS services remain dependencies.

The [native self-hosting record](native-selfhosting.md) documents the delivered
memory improvements, file services, explicit compiler capacities and generation
evidence. A reclaiming native memory policy, broader targets, full language coverage
and target-device acceptance remain open. The extension `.kn` alone does not prove
implementation independence or production readiness.
