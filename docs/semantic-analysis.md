# Semantic Analysis

© Orbis Elite, Inc.

## Delivery contract

Distribution 0.6.0 adds a bounded semantic inspection library written in Kelorin.
It consumes source through the retained schema-1 parser, collects environments
and declarations, resolves name candidates, records closure dependencies, and
inspects explicit module interfaces. Input is never executed. Imports are not
opened, canonicalized, downloaded, or initialized.

This is an experimental compiler component, not a replacement for the active
frontend. The existing compiler still emits format-4 bytecode through the trusted
bootstrap. Language behavior, runtime limits, builtin APIs, and project commands
are unchanged by this inspection component. Later distributions add bytecode
self-compilation and a separate bounded native backend; see [compiler generations](compiler-generations.md)
and [native compilation](native-backend.md). General static typing, a language
server, and a registry remain unfinished.

## Public entry points

| Module | Function | Result |
| --- | --- | --- |
| `compiler/selfhost/semantics.kn` | `analyze(source, path)` | Semantic model for source text; path identifies diagnostics only |
| `compiler/selfhost/interfaces.kn` | `describe(model)` | Detached summary of explicitly exported declarations |
| `compiler/selfhost/interfaces.kn` | `check(model, dependencies)` | Direct member inspection using supplied dependency summaries |

Use text arguments for source and path. Pass unmodified models from `analyze`
and summaries from `describe`; these mutable maps are not an interchange format
for arbitrary or untrusted caller-assembled trees. `check` accepts a map keyed
by the exact relative import strings written in the inspected module. It does
not infer which filesystem file a key represents.

For a working example:

```sh
./build/kelorin run examples/semantics/main.kn
```

Expected output:

```text
Kelorin-authored semantic analysis
answer
deferred
1
```

## Completion and findings

`ok` means that the analysis pass completed within its component limits. It does
not mean the inspected program will execute successfully. A syntactically valid
program can contain unreachable failures, a function that is never called, or a
binding whose presence depends on an earlier branch. Rejecting every such case
would change the current language.

`diagnostics` contains parser or analysis-limit errors. `findings` contains
advisory warnings about operations if reached. Semantic warnings do not change
compiler acceptance or the model's `ok` flag. There is no automatic repair or
execution through this API.

When parsing fails, no semantic scopes, symbols, or references are produced.
When candidate resolution exceeds its limit, the model is partial, `ok` and
`complete` are false, and its tables must not be used for executable lowering.
The retained syntax report still describes the successful parse independently.

## Model schema 1

| Field | Contract |
| --- | --- |
| `schema` | Integer `1` |
| `path` | Caller-supplied diagnostic identity |
| `syntax` | Full retained parser report; see `syntax-parser.md` |
| `ok`, `complete` | Both true only when collection and resolution finish |
| `diagnostics` | Structured parser or semantic-limit errors |
| `findings` | At most 32 advisory diagnostics |
| `findings_truncated` | True if additional findings were omitted |
| `scopes` | Ordered environment records; module scope has index 0 |
| `symbols` | Ordered declarations, beginning with the runtime builtins |
| `references` | Name reads and writes in structural evaluation order |
| `captures` | Per-reference external candidate dependencies |
| `imports` | Explicit source import declarations with pending resolution |
| `exports` | Symbol indices for explicit exported bindings and functions |
| `members` | Retained member accesses; member names are not lexical references |
| `order` | Final internal traversal event number, not an execution timestamp |

Integer identities are local indices into the containing model. `-1` means no
identity. They are deterministic for identical input and implementation version;
they are not persistent identifiers across edits or releases. No hash-map
iteration is used to establish declaration or reference ordering.

### Scopes

Each scope has `parent`, `owner`, `node`, `kind`, and `names`. `owner` is the
containing function node index or `-1` for module execution. `names` maps a name
to its declaration indices in source traversal order. `kind` is `module`,
`function`, or `block`.

A function's parameters and outer body occupy one environment. A nested explicit
block creates another. An `if` or `while` does not independently create a scope;
its braced body does. A `for` creates one environment around its clauses and body. Branch declarations without braces therefore belong to the
surrounding environment. Builtins are installed in the module environment itself.

### Symbols

Each symbol contains `name`, `kind`, `scope`, `owner`, `node`, `mutable`,
`conditional`, `repeated`, `order`, `exported`, and `arity`.

Kinds are `builtin`, `function`, `parameter`, `binding`, and `import`. Builtins
have `node = -1`. Parameters, functions, imports, and builtins are immutable
bindings; `var` bindings are mutable. This flag describes reassignment, not the
mutability of an object reachable through a binding. A `let` holding a list may
still refer to a mutable list.

`arity` is the parameter count for a function or builtin, otherwise `-1`.
`exported` records an explicit source export. Import records separately contain
`path`, `alias`, `symbol`, `node`, and `status = "pending"`.

### References

Each reference contains `scope`, `owner`, `node`, `name`, `access`, `conditional`,
`repeated`, `order`, `status`, `symbol`, and `candidates`. `access` is `read` or
`write`. Initializers are inspected before their new binding is introduced;
assignment values are inspected before the assignment's write event. Calls
inspect the callee before arguments. Binary operands preserve their order, and
short-circuit right operands are marked conditional.

| Status | Meaning |
| --- | --- |
| `resolved` | One fixed candidate is established by the conservative rules; `symbol` is its index |
| `deferred` | Candidate declarations exist, but control flow, repetition, or capture timing prevents a fixed target; `symbol = -1` |
| `unresolved` | No eligible lexical declaration is available; `symbol = -1` |

Candidates are ordered from inner scope to outer scope, then by declaration
order within each scope. Current-function declarations normally participate only
if introduced before the reference. A repeated context also considers later
same-environment declarations as possible previous-iteration bindings. Outer
function/module environments retain all potentially relevant declarations,
including declarations written after a closure's definition.

Resolution stops searching parents when a definitely present local binding or
builtin provides a fallback. A singleton ordinary candidate is fixed only when
it belongs to the same function owner, precedes the reference, and is neither
conditional nor repeated. A singleton builtin is fixed independently of owner.
All other nonempty sets remain deferred. The model deliberately overapproximates
some candidates: it does not execute conditions, prove reachability, reason about
call timing, or merge branch states. `resolved` identifies a binding if lookup is
reached; it does not promise the whole program reaches that operation.

### Captures

Each capture has `function`, `reference`, `symbol`, `access`, and `status`.
It records one external candidate for one reference inside a function. Multiple
references can repeat the same symbol; these are not a deduplicated closure
allocation layout. Builtins may be external environment dependencies too.

For example, a closure may read an outer `x` before a later `x` is declared in
its nearer captured environment, then read the nearer value on a later call.
Selecting a static slot solely from source order would be incorrect. The current
model preserves both candidates and marks the reference deferred. Future lowering
must retain environment-based lookup until stronger analysis proves equivalence.

### Members and interfaces

A member record contains `node`, `object`, and `name`. The object is a syntax-node
index. Member names are not looked up as lexical variables.

`describe` returns `schema`, `path`, `ok`, and an `exports` list. Each export has
`name`, `kind`, `mutable`, and `arity`. The summary copies these fields, so changing
an exported summary entry does not change its source symbol. Duplicate exported
names remain visible; a summary does not certify successful initialization.

`check` returns `ok` and `members`. Each member result has `node`, `name`, `status`,
`import`, and `export`; the last two are indices or `-1`. A direct name or grouped
name with exactly one candidate import binding can be matched to a dependency.
The statuses are:

| Status | Meaning |
| --- | --- |
| `present` | Exactly one matching explicit export exists in the supplied summary |
| `missing_export` | The supplied valid summary has no matching export |
| `ambiguous_export` | More than one matching exported declaration exists |
| `pending` | Import identity is known but no dependency summary was supplied |
| `invalid_dependency` | The supplied summary came from unsuccessful analysis |
| `dynamic` | Object identity is not a unique direct import binding |

These statuses do not affect `check.ok`, which describes successful inspection.
`present` does not establish import initialization, existence on disk, an acyclic
graph, argument correctness, or successful access at runtime. Assigning a module
to another binding does not propagate its interface through that alias. Computed
index accesses and chained members are not treated as direct import members.
Shadowed import names are resolved through scope rules before interface matching.

## Diagnostics and resource limits

Findings reuse the parser's path and UTF-8 byte-span contract and add `node` and
`certainty`. They currently cover:

| Code | Severity / certainty | Meaning |
| --- | --- | --- |
| `duplicate_binding` | warning / `possible` | More than one declaration occupies a name in one environment; reaching both fails |
| `unresolved_name` | warning / `if_evaluated` | No eligible lexical declaration supplies the referenced name |
| `immutable_write` | warning / `if_evaluated` | A fixed target forbids reassignment |
| `resolution_limit` | error | Aggregate candidate edges exceed 512 |

Warnings use whole syntax-node spans. They are not a proof that an operation will
be executed. No duplicate warning is emitted merely because a nested scope
shadows an outer name. Capture-dependent immutable writes remain deferred instead
of being incorrectly attributed to one candidate.

The parser retains its 16 KiB source, 2,048-token, 512-node, 32-recursive-entry,
and eight-syntax-diagnostic ceilings. Semantic candidate edges are capped at 512;
32 warnings are retained with an explicit truncation flag. The iterative semantic
walker avoids recursive descent over long left-associated expressions. Scope,
symbol, reference, and member counts remain bounded by the parser's node limit
plus the fixed builtin inventory. The normal one-million-instruction and 128 MiB
accounted-allocation VM budgets remain unchanged and may fail before component
limits. A VM budget failure is a runtime diagnostic, not a successful model.

## Acceptance and continuation

`make test` includes 20 isolated semantic workloads, each run from source and
serialized bytecode. These cover initializer timing, shadowing, parameter/body
scope, recursive and forward captures, branches, repeated environments, builtin
shadowing, writes, all expression traversal paths, Unicode spans, invalid input,
interfaces, invalid summaries, warning truncation, exactly 512 candidate edges,
an excessive edge count, long expressions, and deterministic identities.

Native tests compare all 32 builtin names/arities against the engine, run 12
binding-behavior programs against the actual runtime, and verify that analysis
does not execute file writes or open absent imports. The existing lexer, syntax,
language, module, data, I/O, project, preview, and simulated desktop suites remain
required. `make test-reference` also compares semantic-workload bytecode against
the preserved reference implementation.

The next implementation target is a verified intermediate representation and
Kelorin-authored lowering. Its first compatibility contract must preserve dynamic
environment operations, module isolation, short-circuit evaluation, and diagnostic
locations. It must not silently replace deferred lookup with a guessed symbol.
Self-compilation and retirement of the bootstrap require their own generation
and reproducibility tests after those components work.
