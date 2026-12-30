# Intermediate Representation and Lowering

© Orbis Elite, Inc.

## Delivered capability

Kelorin 0.7.0 introduces a bounded, Kelorin-authored instruction representation,
a structural and control-flow verifier, source lowering, and canonical inspection
serialization. These components translate all node kinds in the retained syntax
schema currently delivered by the project. They never execute the inspected
source, open its imports, or contact a service.

The default compiler and runtime remain the existing bootstrap. An explicit
selector now routes source/project commands through this IR, the `.kn` linker,
and bytecode emitter. Distribution 0.9.0 adds verified self-compilation of the
bytecode compiler core. The independent test adapter remains useful for
differential acceptance. A native machine-code backend is still separate work.
See [compiler generations](compiler-generations.md) for expanded capacities;
the inspection contracts below retain their ordinary limits.

## Public APIs

| Module | Entry point | Contract |
| --- | --- | --- |
| `compiler/selfhost/lowering.kn` | `build(source, path)` | Parse source, lower instructions, then verify the resulting module |
| `compiler/selfhost/ir_verify.kn` | `verify(module)` | Check a caller-built schema-1 module and return the first structural defect |
| `compiler/selfhost/ir_text.kn` | `encode(module)` | Reverify the current module and return a result containing deterministic inspection text |

The remaining IR storage and schema functions support these components internally.
Use text for source and diagnostic path. Source paths identify diagnostics and
inspection records; they do not authorize file access. Normal VM resource limits
apply to every entry point.

```sh
./build/kelorin run examples/ir/main.kn
./build/kelorin project test compiler/selfhost
```

The inspection example prints:

```text
Kelorin-authored verified IR
2
answer
load
```

The module contains one module-initialization body and one function body. The
function reads `value` through the runtime environment instead of binding it to
a guessed static slot.

## Lowering report

`build` returns `ok`, `diagnostics`, `module`, and `verification`.

- On success, `ok` is true, `module` is the verified schema-1 module, and
  `verification.ok` is true.
- On parsing or emission failure, `ok` is false and `module` is `-1`. No partially
  emitted executable model is exposed as a successful result.
- `verification` is `-1` until verification occurs. A verifier failure preserves
  its report and diagnostics while keeping `module = -1`.

Parser and emission diagnostics carry source spans. Verifier diagnostics identify
body and instruction indices and have their own documented shape below. These
are deliberately distinguishable diagnostic categories.

Advisory findings from semantic inspection do not reject a program during lowering.
The current language permits failures in branches or functions that are never
executed and allows closures to observe later declarations. The new component
preserves those rules through explicit environment operations.

## Module schema 1

| Field | Type | Meaning |
| --- | --- | --- |
| `schema` | integer | Exactly `1` |
| `path` | text | Diagnostic identity |
| `source_bytes` | integer | Original UTF-8 byte length, from 0 through 16,384 |
| `imports` | list of text | Symbolic relative import paths; lowering deduplicates identical strings |
| `bodies` | list of maps | Module body first, followed by function bodies in deterministic discovery order |

A body contains `kind`, `name`, `parameters`, `parent`, and `code`.

The first body has `kind = "module"`, an empty name, no parameters, and
`parent = -1`. Every subsequent body has `kind = "function"`, an identifier-shaped
name, unique identifier-shaped parameter names, and an earlier parent-body index.
A parent index expresses lexical function ownership, not a runtime call frame.
An instruction must declare each function body exactly once from its parent body;
that declaration may itself execute repeatedly, conditionally, or never.

Each instruction contains `op`, `arg`, `offset`, `end_offset`, `line`, `column`,
`end_line`, and `end_column`. Offsets are zero-based UTF-8 bytes with an exclusive
end. Lines and byte columns are one-based. Lowering copies the relevant syntax
node's span, which can cover an entire expression or statement. These spans are
not guaranteed to have the same start as the bootstrap's operator-token diagnostic.

Verification checks coordinate types, ordering, positivity, and bounds against
`source_bytes`; it cannot reconstruct or prove the correspondence to original
source text when only an IR map is supplied.

## Instruction contract

All body targets and identities are zero-based. A jump target is an instruction
index in the current body's `code`. It cannot address another body's stream.
Unused operands must be integer zero. Names remain text, and integer literals
remain decimal text until a backend processes them.

| Operations | Operand | Stack behavior |
| --- | --- | --- |
| `int`, `text` | Literal text | Push one value |
| `true`, `false`, `unit` | Zero | Push one value |
| `load` | Binding name | Lookup in the current environment chain; push value |
| `let`, `var` | Binding name | Pop initializer and declare an immutable or mutable binding |
| `set` | Binding name | Require a value, reassign its runtime binding, and retain the value |
| `pop` | Zero | Remove one value |
| `enter`, `leave` | Zero | Enter a child environment or leave it |
| `add`, `sub`, `mul`, `div`, `mod` | Zero | Consume two operands, push one result |
| `neg`, `not`, `boolean` | Zero | Require one operand and retain one result; `boolean` checks its type |
| `eq`, `ne`, `lt`, `le`, `gt`, `ge` | Zero | Consume two operands, push one result |
| `jump` | Local target | Unconditional branch |
| `jump_false` | Local target | Consume a boolean and branch when false |
| `and`, `or` | Local target | Check a boolean; preserve it on the short-circuit branch and pop it on fallthrough |
| `function` | Function-body index | Create a closure in the current environment and declare its name; no stack value |
| `call` | Argument count | Consume callee and arguments, then push the result |
| `return` | Zero | Return exactly one stack value from a function and unwind its active block environments |
| `halt` | Zero | Finish module initialization with an empty stack and no active child environment |
| `import` | Import-table index | Resolve a linked module at execution time and push its module value |
| `member` | Exported member name | Consume a module value and push the exported value |
| `export` | Binding name | Mark an existing module-level binding exported |
| `list` | Element count | Consume elements in their evaluation order and push a list |
| `index` | Zero | Consume collection and index, then push the indexed value |
| `map` | Operand count: two per entry, at most 256 | Consume alternating keys and values and push a map |
| `float` | Literal text | Push a finite binary64 value |

There are 39 operations. Dynamic type checks, undefined-name errors, mutability
checks, arithmetic overflow, argument counts, collection bounds, and module
initialization remain runtime responsibilities. Structural verification is not
static type checking or a proof of successful execution.

## Lowering rules

The iterative job stack emits operands before operations. It preserves callee
before arguments, left before right, initializer before declaration, and assignment
value before write. Grouping emits no extra instruction. Empty statements emit
nothing. Missing initializers and empty returns produce `unit`.

Short-circuit operations have two distinct stack effects. The right operand is
followed by `boolean`; its evaluation is skipped when the left operand determines
the result. Both paths join with one value.

Explicit blocks emit `enter` and `leave`. A function's outer body shares its
parameter environment, so no extra body-level `enter` is emitted. Nested blocks
still create environments. Functions have separate instruction bodies with an
implicit `unit` return after their explicit statements. Such instructions can be
unreachable after an earlier return and are retained for structural inspection.

Branches and loops use local forward patches and backward targets. Function
creation stays at its declaration site. There is no hoisting, constant folding,
static capture-slot selection, or reordering. An export instruction follows the
binding or function declaration. Import lowering preserves a symbolic path and
an immutable alias binding; opening and linking that path remain separate work.

## Verification procedure

1. Validate module, body, parameter, and import record shapes and limits.
2. Validate every instruction's opcode, operand, source coordinates, targets, and
   function ownership, including unreachable instructions.
3. Require exactly one declaring instruction for each non-module body.
4. Start each body's dataflow at instruction zero with stack height zero and an
   empty child-environment stack.
5. Propagate stack height and the ordered identities of active `enter` sites.
6. Reject disagreement at a control-flow join, stack or scope underflow,
   resource-limit violations, invalid termination, and reachable fallthrough
   beyond the end of a body.

The queue visits each instruction at most once after its state is first assigned.
Incoming edges are compared with that stored state. Copies are made when entering
or leaving scopes, so successor-state mutation cannot change another predecessor.
Equal environment depth alone is insufficient: distinct sibling `enter` sites
must not be merged.

Function returns may unwind child environments, but must have exactly one stack
value. Module halts require no values and no child environments. Imports and
exports are restricted to the module environment. All function bodies are checked
even when no supplied program calls them.

A structurally valid self-loop can pass verification. The verifier does not prove
termination. Instructions that are unreachable receive shape checks but no
invented stack state; an unreachable `pop` is not rejected solely for underflow.
Execution is still subject to the ordinary VM instruction budget.

## Verification report and diagnostics

`verify` returns `ok`, `diagnostics`, and `bodies`. Successful body summaries contain
`reachable` instruction count and `maximum_stack`. After a failure, summaries can
be partial. Do not treat them as a verified executable model.

A diagnostic contains `code`, `message`, `body`, and `instruction`. `-1` indicates
that a particular body or instruction could not be identified. The first error
is returned; malformed nested record shapes are checked before accessing their
contents. Caller mutation invalidates prior verification. `encode` always
reverifies the actual input and never trusts an earlier report flag.

| Codes | Meaning |
| --- | --- |
| `ir_schema`, `ir_body`, `ir_parameter` | Invalid module, body, or parameter structure |
| `ir_instruction`, `ir_opcode`, `ir_operand` | Invalid instruction, unknown operation, or operand contract |
| `ir_location` | Invalid source coordinates or byte bounds |
| `ir_target`, `ir_fallthrough` | Invalid local branch destination or reachable execution past a body |
| `ir_function`, `ir_import`, `ir_export` | Invalid ownership, reference, or module context |
| `ir_stack`, `ir_scope`, `ir_join`, `ir_termination` | Invalid reachable stack, scope, merge, or termination |
| `ir_limit`, `ir_stack_limit`, `ir_scope_limit`, `ir_text_limit` | A verifier resource ceiling was exceeded |
| `ir_instruction_limit`, `ir_body_limit`, `ir_import_limit` | An emission limit prevented a complete lowered module |
| `ir_text_output_limit` | The serializer's conservative output estimate exceeds its text budget |

## Canonical inspection text

`encode` returns a language result. A successful value starts with
`KELORIN-IR 1` followed by tab-separated records and a final newline. Every text
field is lowercase hexadecimal encoding of its UTF-8 bytes. Numeric fields use
decimal notation. Quotes, Unicode, tabs, and line breaks in input cannot become
new records.

| Record | Fields after the tag |
| --- | --- |
| `M` | Hex path, source byte length |
| `I` | Hex relative import path |
| `B` | Body kind, hex name, parent index, parameter count, hex parameter names |
| `O` | Opcode, operand tag `T` or `N`, hex text or decimal operand, line, column, offset, end offset, end line, end column |
| `E` | No fields; closes the current body |

Records follow list order; no map enumeration affects serialization. Identical
modules produce identical text. This is a versioned inspection representation,
not format-4 executable bytecode. No public decoder or production linking command
is shipped in this release.

Before encoding escaped strings, the serializer conservatively reserves metadata
space and checks a 64 KiB output budget. This may reject an output whose exact
size would be somewhat smaller than the budget. It prevents unexpectedly large
hex strings from overflowing the runtime's individual text-value ceiling.

## Resource boundaries

| Resource | Component ceiling |
| --- | --- |
| Input | Parser limits: 16 KiB, 2,048 tokens, 512 nodes, 32 grammar entries |
| Bodies | 32 total, including the module body |
| Imports | 32 symbolic entries |
| Instructions | 512 across all bodies |
| Parameters / call arguments | 64 |
| List literal elements | 256 |
| Reachable value stack | 256 |
| Active child environments | 32 |
| Instruction text operands | 65,536 UTF-8 bytes in aggregate |
| Inspection output | Conservative 64 KiB preflight budget |

No runtime execution or allocation budget is increased. Expensive combinations
can exhaust the VM budget before reaching a component ceiling, particularly when
parsing, lowering, verification, and serialization are composed in one execution.
Such failures remain explicit runtime diagnostics. A ceiling is a maximum, not a
guarantee that every input at that size completes within every other limit.

## Execution evidence and remaining gates

The `.kn` suite runs 26 isolated workloads from source and serialized bytecode.
It covers structural lowering, scopes, branches, short-circuiting, functions,
imports, values, malformed records, invalid ownership, stack and scope joins,
source spans, serialization and mutation, syntax failure propagation, limits,
the exact 512-instruction boundary, long expressions, unreachable instruction
policy, and structurally valid self-loops.

Four portable native test functions exercise the actual Kelorin-authored lowering. A
test-only adapter reads its serialized IR, relocates body-local references and
explicit fixture imports, and feeds the resulting instructions to the current VM.
It contains no syntax lowering. It also saves and reloads the candidate through
format 4 before running it again.

The differential corpus contains 24 successful programs, 15 runtime-failure cases,
and three module scenarios. Successful programs assert their results and effects;
failures compare runtime diagnostic messages. Coverage includes late captures,
recursion, mutable closure state, parameter scope, short-circuit side effects,
argument order, automatic `main`, Unicode, integer boundaries, collections,
module isolation, shared module initialization, and private exports. A separate
inert-input check ensures source file writes and absent imports are not executed
or resolved during lowering. Exact runtime diagnostic-location parity is not
claimed; IR spans currently use retained-node boundaries.

The next implementation gate is a production module-linking and bytecode-emission
path written in Kelorin, with validated decoding, filesystem policy, relocation,
source-location rules, and reproducibility checks. Only after that path passes
broader equivalence tests should it become selectable in the compiler. Full
self-hosting additionally requires building successive compiler generations and
comparing their artifacts and behavior.

## Directory-alias regression

Distribution 0.7.1 adds a fifth IR acceptance function on Unix hosts. An explicit
directory symbolic link exercises both importing and supplied-module path aliases
through the existing compiler, IR candidate, and saved/reloaded bytecode. The
adapter canonicalizes both sides before matching while preserving original
source metadata. The regression reproduced the 0.7.0 lookup panic before the
correction and passes afterward. It adds two scenarios to the 42 portable cases.

## Compiler integration

Distribution 0.8.0 delivers bounded module linking and executable byte emission
behind `--compiler=kelorin`. The actual emitter is exercised by the differential
corpus; the original test adapter remains an independent comparison path. See
[compiler contract](kelorin-compiler.md) for ownership, limits, and next gates.
