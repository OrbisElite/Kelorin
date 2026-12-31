# Release Notes

© Orbis Elite, Inc.

## Unreleased

- A connection that asks for TLS and finds no usable library becomes unusable.
  It never continues in plain text. See [TLS and HTTPS](tls.md).
- `kelorin project lock directory` rewrites digests already named in
  `kelorin.lock`. `kelorin package verify` and `kelorin package install` check a
  lock and restore pinned files from a local mirror. No network registry is
  included. See [package lock](package-lock.md).
- VM applications no longer stop at one million instructions. `KELORIN_STEP_LIMIT`
  restores a ceiling when a host needs one.
- Added a tracing collector for VM applications. Unreachable values, including
  cycles, are reclaimed; the default ledger is 1 GiB of live storage and can be
  changed with `KELORIN_MEMORY_LIMIT_MIB`.
- Raised application call depth from 128 to 2,048.
- Resolved names through integer IDs instead of text hashing on every access.
- Native applications no longer stop at one million visits, and accept
  `KELORIN_STEP_LIMIT` like the VM. Their call depth is now 2,048.
- Native programs reclaim unreachable values, including cycles, with a collector
  built into each executable. The heap grows on demand up to 1 GiB, or
  `KELORIN_MEMORY_LIMIT_MIB`, and replaces the fixed 64, 256 and 512 MiB arenas.
  A collection stops the program while it runs. `--service` now changes only the
  assembly ceiling. See [native memory](native-memory.md).
- Raised application limits in the VM and native output: text and bytes to 64 MiB,
  lists and maps to 16,777,216 entries, file transfers and `file_write_parts` to
  64 MiB, and one stdin or TCP read to 1 MiB. Limits for source literals, bytecode
  constants and embedded compiler requests are unchanged. Decoding bytes no longer
  returns `too_large`.
- Text length no longer rescans the text in the VM, and indexing or slicing ASCII
  text no longer scans from the start in either path.
- Native map removal no longer moves later entries, and native `text_contains` no
  longer restarts its comparison at every position.
- Fixed native stdout, stderr and TCP writes that could lose data when the host
  accepted only part of a buffer.
- Native maps use a hash index above eight entries instead of a linear search.
- The VM decodes bytecode once, resolves variable positions before running, and
  no longer allocates for calls or for blocks without declarations. Results and
  diagnostics are unchanged.
- `--compiler=kelorin` accepts programs of up to 64 modules, 64 KiB per module and
  1 MiB in total, the same capacity the compiler uses to build itself. The
  compiler VM can hold 1 MiB of text so a module just over that ceiling is
  rejected by the lexer.
- The pinned toolchain is 1.101.0.
- The language server adds completion, hover text, call help, symbols, and
  navigation across modules. It resolves imports from the location of the document,
  uses unsaved text of open modules, and reports UTF-16 positions.
- Editor package 0.7.0, plus support files for eight further editor families and
  `scripts/install-editor-support.sh`. See [editor support](editor-support.md).
- The formatter ignores braces inside strings and comments.
- Added `for`, `break` and `continue` to both bytecode compilers and to native
  output. The three words are now reserved: programs that used them as names must
  rename them. Bytecode remains format 4.
- Native branch and loop bodies accept a single statement without braces.
  Declarations in that position still require them.
- Added map literals, `{"name": value}`, with up to 128 entries. They use one new
  instruction appended to format 4: existing bytecode still runs, while older
  runtimes reject programs that contain a map literal.
- Added `to_text` and `to_integer`. Global bindings with those names must be renamed.
- Added finite 64-bit floats: literals, arithmetic, comparison, text conversion, and
  `library/math.kn`. New global names are `float`, `to_float`, `float_truncate`,
  `float_sqrt` and `float_bits`. Float literals use one appended format-4 instruction.
- Native integer addition and equality no longer allocate when one side is a known
  integer. A binding initialized that way now has a fixed integer type.
- Added the `json`, `csv`, `encoding`, `path`, `random`, `test`, and `http` library
  modules. See the next entries for https.
- Added cooperative tasks, deadlines, and cancellation to the VM and native output:
  `task_spawn`, `task_join`, `task_yield`, `task_cancel`, `task_current`, `task_wait`,
  `task_wake`, `task_deadline`, and `clock_monotonic_ms`. Global bindings with those
  names must be renamed. All tasks share one thread. Bytecode remains format 4. See
  [tasks and timeouts](concurrency.md).
- Added the `task` library module, and `_within` functions with a time limit to `net`.
- `http.serve` answers up to 128 connections at the same time and limits the time of
  every phase; client requests end after 60 seconds. Longer exchanges need other
  limits. Handlers can now overlap when they wait.
- Extended `collections` with stable sorting, searches, queues, and sets; `text` with
  splitting, replacing, trimming, padding, and classification; and `time` with
  calendar dates, ISO 8601, and durations. Existing exports are unchanged.
- Native output contains only the functions a program can reach, and accepts up to
  1,024 functions. Unused functions are still checked.
- Native TCP operations return the same failure codes as the VM. A client that
  disconnects no longer ends a native server.
- HTTP bodies are accepted up to 1 MiB by default and 64 MiB at most; JSON output may
  reach 64 MiB.
- Added TLS to the VM and native output: `tls_connect`, `tls_identity`, `tls_accept`, and
  `tls_finish`, and the `tls` library module. Global bindings with those names must be
  renamed. The TLS library of the host is loaded only when a program uses it. Bytecode
  remains format 4. A Mac without additional packages has TLS 1.2 clients and no server.
  See [TLS and HTTPS](tls.md).
- `http` accepts https URLs and serves https with `http.listen_tls`. Certificate and host
  name are always checked. The code `tls_unsupported` no longer exists, and the result of
  `http.parse_url` has the new key `secure`.
- Native `tcp_connect` finds host names and tries every address, like the VM. A name that
  does not exist now returns `io_error` instead of `invalid_address`.
- `files.read_lines` and text splitting through `text.kn` now work in native programs.
- Added the [standard library](standard-library.md) reference and `examples/library`.
- `check`, `project check` and the language server report undefined names,
  assignments to immutable bindings, missing module members, wrong argument
  counts and duplicate declarations, but only where evaluation would always fail.
  Scripts that relied on `check` accepting such programs will now see status 1;
  `run` and `compile` accept them as before. See `checking.md`.
- `check`, `project check`, `native check` and the language server warn about
  unused local bindings, unused imports and unreachable statements. Warnings do
  not change the exit status.
- `check` reports every finding in a file, up to 100. Text output has one line per
  finding, without the former summary line for several failures.

## 0.13.0 — Native compiler reproduction

- Added `compiler/native/main.kn`: relative source graph discovery, native assembly
  emission and no-replace output publication in Kelorin.
- Added native regular-file reads/writes, text-fragment output, canonical paths and
  fresh process argument snapshots; source and bytecode commands accept `--` args.
- Recycled uncaptured bootstrap lexical environments, preserved closure ancestors,
  restored execution boundaries after failure, and cached immutable compiler data.
- Added an explicit 512 MiB / 50-million-visit / 8 MiB-output native compiler profile.
  Ordinary application ceilings remain unchanged.
- Added native generation comparisons, seed recovery, source-independent execution,
  file/argument boundaries, concurrent publication and Linux fault injection.
- Retained bytecode format 4 and native value profile 3; rebuild saved compiler
  artifacts for the expanded builtin/API inventory.

Current acceptance is documented in `native-acceptance.md`. Native Mac execution
for this distribution remains pending. Approved assets, LICENSE, NOTICE and desktop
adapters are preserved. This is a development milestone, not a general production
or full-toolchain independence declaration.

## Compiler 0.12.0

Native value profile 3 adds heterogeneous/nested values, data-valued functions,
globals, results, UTF-8 decoding, ordered map-key snapshots and text joining.
Production frontend and bytecode-backend components execute natively. Their
output is compared with the VM, and native-produced bytecode is executed.

The active compiler has 24 `.kn` modules. Bytecode remains format 4; the native
report changes to profile 3 with validated `assembly_parts`. Rebuild saved compiler
artifacts. Ceilings are 32 modules, 384 functions, 128 globals and 1 MiB assembly;
existing runtime arena, call and visit limits remain in force.

Current evidence uses Rust 1.75.0; the existing 1.99.1 pin is retained. Pinned-toolchain
and 0.12.0 Mac acceptance remain required. The owner's preceding 0.11.0 Mac run
is accepted. Whole-compiler native allocation, file services, driver and native
self-generation are still open. Existing artwork, license and desktop adapters
are preserved. See [acceptance](native-acceptance.md) for exact evidence.

## Compiler 0.11.0

Native profile 2 adds relative module graphs, isolated namespaces, explicit
exports, private-helper enforcement, cycle rejection, and canonical import
identity. Unicode text, immutable bytes, integer lists, and text-keyed integer
maps now compile to native code with checked bounds and a 64 MiB process-owned
arena. Mutable aliases survive backing-buffer growth. Collections and helper
signatures remain restricted; this is not the complete bytecode language.

`native check` validates without output or a linker. `project native` builds the
project entry. Saved compiler native workflows use `native_imports` and
`native_graph`; rebuild saved compilers from 0.11.0 before using that interface.
The active graph grows from 18 to 21 `.kn` modules while retaining three exact
bytecode generations. Bytecode format 4 and ordinary application limits remain.

Full Make acceptance passes with Rust 1.75.0 and pinned 1.99.1: 30 unit tests,
23 generation workflows, 29 compiler workflows, and 124 native checks. The
reference suite with 1.99.1 retains 289 exact corpus compilations. Profile-2
Linux execution passes; two targets emit deterministically. The owner accepted
0.10.0 native execution on the Intel Mac; 0.11.0 requires a new target run.

The complete compiler still cannot compile itself natively. The actual module
ceiling and additional dynamic-value, global, function-signature, and host-service
blockers are documented in [native self-hosting](native-selfhosting.md). This is
a development distribution. Approved assets, integrations, preview sources,
LICENSE, NOTICE, and retained reference sources are preserved.

See [native contract](native-backend.md), [memory](native-memory.md),
[acceptance](native-acceptance.md), and [building](building.md).

## Compiler 0.10.0

Native scalar profile 1 adds `.kn` planning, integer/boolean validation, direct
functions, lexical locals, control flow, checked arithmetic, assertions, and
literal Unicode output. The emitter supports x86-64 Linux and Mac assembly;
actual Linux execution passed. Mac native execution subsequently passed in the
owner screenshots dated 2026-10-21 at 13:49 through 13:50.
`native build` creates an executable, while `native emit` writes assembly.
A saved compiler can provide the native entry without rebuilding the seed.

Snapshot import agreement is validated in `.kn`. The compiler graph grows from
14 to 18 modules while retaining three exact generations and format-4 bytecode.
Ordinary runtime limits and the default source compiler are unchanged.

Native publication uses private same-filesystem staging and no-replace hard-link
publication. Existing outputs and symlinks are preserved. The system assembler,
linker, loader, and host compiler runtime remain explicit dependencies.

Full Make acceptance passes with Rust 1.75.0 and pinned 1.99.1: 30 unit tests,
20 generation workflows, 29 compiler workflows, and 67 native checks. The reference
suite retains 289 exact corpus compilations. Local scalar timings are documented
with raw samples and do not establish general performance superiority.
Approved assets, integrations, preview sources, LICENSE, NOTICE, and the retained
reference implementation are unchanged. See [native compilation](native-backend.md)
and [native acceptance](native-acceptance.md).

## Compiler 0.9.0

The Kelorin-authored bytecode compiler now compiles its 14 active modules and
reproduces two further generations with exact byte equality. `selfhost verify`
checks the process; `selfhost build` saves the verified result to a fresh path.
`--compiler-bytecode=path` selects a saved compiler for source/project commands
or another compiler build. The saved-seed path does not rebuild embedded
components through the native frontend.

A fixed compiler capacity profile is isolated from ordinary execution. Generation
rebuilds use captured source bytes, canonical paths, and checked import edges.
Validation remains active throughout. Existing outputs and symlink destinations
are preserved. The source snapshot is not a multi-file filesystem transaction,
and output writes are not atomic publication.

Strict builds and full Make acceptance passed with Rust 1.75.0: 30 native tests,
17 generation checks, 29 compiler workflow checks, 13 backend workloads, and
289 default-engine byte-identical reference compilations. Source-free saved
compiler use, saved-seed rebuilding, and ordinary-budget isolation are covered.
The earlier 0.8.0 package passed the owner's displayed Mac tests on 2026-09-29
at 20:06 through 20:07. Target acceptance for 0.9.0 subsequently passed in the October 20 owner screenshots.

This is self-compilation of the bytecode compiler core. Host orchestration and
runtime execution still require their current implementation; native code
emission and complete toolchain independence are not delivered. See
[compiler generations](compiler-generations.md) for commands and precise limits.

## Compiler 0.8.0

The `--compiler=kelorin` selector enables the Kelorin-authored source compiler.
Lexing, parsing, retained IR lowering, graph checks, relocation, constant interning,
and format-4 byte emission run from `.kn`. The host resolves canonical files,
reads bounded source snapshots, invokes components, validates returned bytes,
and performs requested output or execution. Source and project commands work;
the default bootstrap is retained.

New modules include `link_graph.kn`, `linker.kn`, `bytecode.kn`, and
`compiler_api.kn`. Trusted components are embedded with no filesystem fallback.
A bounded plain-data bridge rejects executable values and cyclic data. Target
programs remain inert while compiling. Graph capacity is checked before costly
instruction-flow verification; accepted mutable input is always reverified.

Acceptance contains 25 native tests on Unix hosts, 13 backend workloads, and
29 compiler workflow checks. All 44 IR program/module scenarios additionally
exercise the real selected compiler and check exact bytecode load/save identity.
The retained default-engine corpus produces 289 byte-identical reference
compilations; 11 explicit reference programs cross-execute. The new frontend's
layout differs, so cross-frontend byte-for-byte identity is not claimed.

Strict Make acceptance passed with Rust 1.75.0; locked offline Cargo acceptance
passed with Rust 1.91.1. Owner screenshots from 2026-09-29 at 00:23:48, 00:23:56,
00:24:07, and 00:24:12 confirm full 0.7.1 Mac acceptance. Version 0.8.0 requires
a fresh target run. Native desktop and editor visual acceptance remain separate.

The compiler has explicit limits: 16 modules, 16 KiB source per module, 64 KiB
aggregate source, and 64 KiB output, alongside parser, IR, transfer, and VM budgets.
See [compiler contract](kelorin-compiler.md). Compiler-source capacity and
successive compiler generations are the next gates. Approved assets, native
adapters, reference sources, LICENSE, and NOTICE remain unchanged.

## Compiler 0.7.1

This patch corrects path identity in the test-only IR relocation adapter. Import
paths and supplied module paths are both canonicalized before comparison.
Original source paths remain intact in candidate program metadata. Unresolved
fixture paths now produce descriptive failures. The production frontend, runtime,
bytecode format, and Kelorin-authored components are unchanged.

Owner screenshots dated 2026-09-28 at 19:39:35, 19:39:58, and 19:40:02 show
26 IR workloads passing, then 19 native tests passing and one failing in module
isolation. The sequence stopped at `make test`; reference tests and subsequent
commands were not reached. Version 0.7.0 did not pass full target acceptance.

A directory-alias regression reproduces the same lookup panic before correction.
It checks both symbolic module and importing paths against the existing compiler,
the IR candidate, and saved/reloaded candidate bytecode. This regression runs on
Unix hosts, including the target system. Native test count is 21 on those hosts
and 20 elsewhere. Two additional module scenarios extend differential coverage
from 42 to 44 scenarios on hosts running this regression.

Strict Make acceptance and reference comparisons passed with Rust 1.75.0;
locked offline Cargo acceptance passed with Rust 1.91.1. All 26 IR workloads,
10 explicit cross-execution programs, and 276 byte-identical corpus compilations
remain covered. A new run on the owner's Mac is required to confirm this patch.
Approved assets, native integrations, LICENSE, and NOTICE remain unchanged.

## Compiler 0.7.0

This development release adds Kelorin-authored IR storage, a shared 39-operation
schema, control-flow verification, syntax lowering, and deterministic inspection
serialization. Separate function bodies retain environment-based lookup and
closure creation at the original declaration site. The production compiler,
runtime, command set, and bytecode format 4 remain unchanged apart from the
reported distribution version.

The verifier checks malformed maps before graph traversal, local targets,
function ownership, stack effects, termination, and environment identity at
joins. Lowering preserves operand order, branch behavior, short-circuiting,
parameter/body scope, symbolic imports, and explicit exports. Serialization
reverifies mutable input and hex-encodes text to prevent record injection.

Acceptance includes 26 `.kn` workloads from source and bytecode, four new native
tests, and 42 differential program/module scenarios. Candidate instructions run
through the current VM directly and after saving/reloading bytecode. The corpus
checks successful assertions and matching runtime-failure messages. Native test
count is now 20; exact runtime diagnostic-location parity remains future work.
Ten explicit programs cross-execute between engines, and 276 corpus compilations
match the preserved reference byte-for-byte. Strict Make acceptance passed with
Rust 1.75.0; locked offline Cargo tests passed with Rust 1.91.1.

The owner's screenshots dated 2026-09-28 at 00:53:27, 00:53:38, and 00:53:42
confirm the complete 0.6.0 acceptance sequence on the target Mac, including 250
reference comparisons and the semantic example. That evidence is retained as
the target baseline. This 0.7.0 distribution still requires its own Mac run.

The working example is `examples/ir/main.kn`. The exact API, limits, inspection
format, test-adapter boundary, and remaining self-hosting gates are documented in
[intermediate representation](intermediate-representation.md). Runtime resource
budgets are unchanged. The approved assets, native integrations, preserved
reference engine, LICENSE, and NOTICE retain their preceding bytes.

Next work is production module linking and bytecode emission in `.kn`, followed
by an explicitly selectable compiler path and compiler-generation comparisons.
The test adapter is not a delivered production backend.

## Compiler 0.6.0

This development distribution adds semantic inspection written in Kelorin over
the retained schema-1 syntax tree. The active bootstrap, runtime, syntax, public
builtins, and bytecode format 4 remain compatible. It is not yet a self-hosted
compiler or a production release.

- Deterministic scope, symbol, and reference tables with initializer/write order.
- Conservative name candidates that preserve branch-dependent and late-captured
  bindings; per-reference capture records distinguish reads and writes.
- Structured advisory findings for unresolved names, duplicate environment
  declarations, and writes to fixed immutable bindings.
- Detached export summaries and direct import-member checks against explicitly
  supplied dependency summaries, without filesystem access or source execution.
- Iterative traversal, a 512-candidate-edge bound, 32 retained findings, and
  explicit partial-model and truncation contracts.
- Twenty isolated `.kn` semantic workloads, a working inspection example, and
  three native acceptance tests including 12 runtime behavior fixtures and all
  32 builtin names/arities. The existing ten lexer/parser workloads remain.
- Sixteen native tests pass; nine explicit programs cross-execute between engines;
  250 successful corpus compilations match the reference byte-for-byte.
- English API documentation, accurate file notes, and blank spacing between
  standalone comment groups and code in maintained `.kn` sources.

Strict builds and the full Make suite passed on the development host using
Rust 1.75.0. Locked offline Cargo tests passed with Rust 1.91.1. Component limits
remain subject to the unchanged execution and allocation budgets; analysis can
fail before a component ceiling on expensive input. See
[semantic analysis](semantic-analysis.md) for exact fields, limits, and meaning.

`ok` describes completion of analysis, not proof that a program will execute
successfully. Findings are advisory. Candidate captures are not a closure memory
layout, and interface presence does not certify dependency initialization. No
static type system, native emitter, language server, or automatic registry
recognition is introduced.

The approved artwork, desktop resources, editor package, preserved reference,
LICENSE, and NOTICE are byte-identical to the preceding archive. Native desktop
appearance remains a separate acceptance item. The last supplied target-device
confirmation is 0.4.0; a fresh 0.6.0 Mac run is still required.

Next work: verified intermediate representation and `.kn` lowering that retain
existing environment lookup, control flow, module behavior, and source locations.

## Compiler 0.5.0

This distribution adds a retained syntax parser written in Kelorin. It preserves
the active Rust bootstrap, bytecode format 4, built-in names, and user-program
behavior. The parser does not yet replace compilation or produce executable code.

- Full token byte spans and structured English diagnostics, preserving the
  existing `lexer.tokenize` result API.
- Retained declarations, functions, modules, control flow, and expression trees;
  explicit precedence, associativity, source spans, and schema-1 field contracts.
- Context checks, signed-integer boundaries, bounded recovery and resource limits.
- Ten isolated `.kn` acceptance workloads and 109 bootstrap acceptance comparisons.
- Source/bytecode parity, 13 native tests, and 230 corpus bytecode comparisons.
- Working syntax inspection example and consistent English source-note headers.

Current component limits: 16 KiB input, 2,048 tokens, 512 nodes, 32 recursive
grammar entries, and eight syntax diagnostics. Normal runtime budgets still apply.
The limit tests do not increase VM allowances. See [syntax parser](syntax-parser.md)
and [source comments](source-comments.md) for exact scope and conventions.

`compiler/selfhost/tests.kn` is now the fast combined project smoke test. The
original lexical suite is retained as `lexer_tests.kn`; `make test` runs the full
set. The optional C reference remains unchanged. Artwork, desktop build 6, the
editor package, LICENSE, and NOTICE are retained.

The owner's 0.4.0 Mac acceptance remains the last target-device confirmation.
This 0.5.0 package needs a fresh Mac test before target acceptance is recorded.
Next work: semantic analysis in `.kn`, followed by verified IR and lowering.

## Compiler 0.4.0

The active compiler and runtime migrate to Rust. Source syntax, built-in APIs,
local project format 1, and bytecode format 4 are retained. The engine has no
external crate dependencies and forbids unsafe code in its crate. The preceding
C implementation is preserved under `bootstrap/` for optional comparisons;
`make engine` and normal language commands do not invoke it.

Eight explicit programs cross-execute between engines. Another 221 successful
corpus compilations match the reference byte-for-byte. Existing behavior suites,
eleven native boundary/lexical tests on the development Unix host, the Kelorin-authored lexer suite, and locked
offline Cargo builds pass in the development environment. Rust 1.75.0 and 1.91.1
were tested; this is not acceptance of every newer toolchain or target device.

`compiler/selfhost/lexer.kn` is a working lexical foundation in Kelorin. It is
independently tested, including ten native/token comparisons, and does not yet
replace the active frontend. The compiler is not self-hosted, and this migration
does not add static typing, an LSP, native application generation, or a package
registry. See `bootstrap-migration.md` and `self-hosting.md`.

Resource accounting and file-handle ownership change. The 128 MiB accounting
budget is not an RSS cap; exhaustion points can differ from the reference.
Existing bytecode retains format 4, subject to the runtime API-version caveat
introduced in 0.3.0. No blanket format migration is required for this release.

The owner's screenshot dated 2026-09-25 13:10:04 confirms 0.3.0 on the target Mac.
The new Rust engine requires a fresh build and acceptance run there. Desktop
artwork, native preview adapters, LICENSE, and NOTICE remain unchanged.

## Compiler 0.3.0

This development release adds explicit operation results, immutable byte buffers,
fifteen result/byte/file built-ins, and seven additional algorithms written in
`.kn`. The local project CLI can initialize, check, run, test, and build a project.
The included `examples/project` reads an input file and verifies its behavior.

Bytecode remains format 4. Existing format-4 programs can run when their global
names do not collide with the new built-ins. Programs using new APIs require
runtime 0.3.0 or newer; the bytecode header does not encode a minimum runtime
version. New global names must be considered during migration. File access is
not a sandbox and runs with normal process permissions.

Writes create new files exclusively; existing destinations are preserved. File
operation and text-decoding failures return explicit results. Type/arity mistakes,
invalid result extraction, and resource limits still produce fatal diagnostics.
No general exception handling, automatic update service, dependency registry, or
native machine-code generator is introduced by this release.

Read [Results, Bytes, and File Access](results-and-files.md) and
[Local Projects](projects.md) for precise contracts and remaining limitations.
The 0.2.0 baseline passed on the owner's Mac in the screenshot dated
25 September 2026, 01:29:18. Acceptance of the new release on that device remains
pending. Desktop artwork and live-preview code are not changed.

## Compiler 0.2.0

This development release expands data processing with lists, maps, indexing,
thirteen data/text built-ins, and seven algorithms implemented in `.kn` modules.
The complete program in `examples/data/main.kn` demonstrates local text processing
and word counting. No network, registry, or external service is used.

### Compatibility and migration

- Bytecode format is now 4 (`KELBC004`). Recompile source; formats 1-3 are rejected.
- List literals and postfix indexing are supported. Index assignment and trailing
  literal commas are not supported.
- `length` accepts collections as well as text; `type_of` adds list and map.
- New built-in names occupy each module's global scope. Rename conflicting global
  declarations. This is not a change to the reserved-word list.
- Collection values are mutable references even through `let` or exported bindings.
  `let` and module member access do not imply deep immutability. Existing primitive
  binding semantics remain unchanged.
- Current text operations use Unicode scalar indices without normalization.
- The editor package is updated to 0.2.0 with data function highlighting, square
  bracket editing support, and examples. Interactive installation is still pending.

See `collections.md` for exact contracts and limitations. The original developer
handbook, edition 1.0, documents the 0.1.2 snapshot; use the current source contracts
and these release notes for changes after that snapshot.

### Evidence and scope

The 0.1.2 module release was confirmed on the owner's Mac in the supplied
25 September 2026 screenshot. This does not automatically establish acceptance
of 0.2.0. New target-device testing is required. No change to the desktop artwork,
live-preview code, or license is part of this release. The exterior live-preview
symbol, public registry recognition, structured errors, file access, project
commands, native machine-code output, and self-hosting remain unfinished.
