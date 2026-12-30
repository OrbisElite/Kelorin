# Kelorin-Authored Syntax Parser

© Orbis Elite, Inc.

## Delivered contract

Compiler distribution 0.5.0 includes a retained source parser implemented in
Kelorin. The active bootstrap engine remains unchanged in architecture. This
component is a development API, not a replacement compiler, type checker, module
resolver, language server, or claim of complete self-hosting.

The parser consumes source text as data. It neither executes the supplied source
nor opens its imports. Existing .kn files remain free of mandatory branding text
inside their program contents. Header comments in the delivered project explain
its own implementation; they are not a requirement imposed on user programs.

## Public entry points

| Component | API | Result |
| --- | --- | --- |
| `lexer.kn` | `tokenize(source)` | Existing result envelope containing tokens, or the original lexical error code/message |
| `lexer.kn` | `analyze(source, path)` | Map with `ok`, `tokens`, and structured `diagnostics` |
| `parser.kn` | `parse(source, path)` | Schema-1 report with retained nodes, root index, tokens, diagnostics, and completion state |

Both arguments must be valid Kelorin text values. `path` is a diagnostic identity,
not a filesystem request. This is an experimental component API; incompatible
schema changes require an explicit version and migration note.

```kn
import "../../compiler/selfhost/parser.kn" as parser;

fn main() {
    let report = parser.parse("export let answer = 42;", "answer.kn");
    assert(report["ok"]);
    let module = report["nodes"][report["root"]];
    let binding = report["nodes"][module["items"][0]];
    assert(binding["name"] == "answer");
}
```

The relative import above is appropriate for a source file under `examples/syntax/`.
Adjust it to the actual caller location. Run the shipped example with:

```sh
./build/kelorin run examples/syntax/main.kn
```

## Report and ownership

| Field | Meaning |
| --- | --- |
| `schema` | Integer `1`, the current retained-tree representation |
| `path` | Caller-supplied source identity |
| `ok` | True only when lexing and parsing finish with no diagnostic |
| `root` | Module node index on success; `-1` on any error |
| `tokens` | Ordered lexical records, with one final `end` token on lexical success |
| `nodes` | Flat, deterministic append-order node pool; children precede parents |
| `diagnostics` | Ordered error records, bounded as described below |
| `complete` | Parsing reached the end token without a terminal resource failure |

`complete` does not mean valid. Recovery can reach the end of a malformed source;
`ok` remains false and `root` remains `-1`. On errors, the nodes are partial
inspection data and can contain orphaned subtrees. Never lower or execute a report
unless `ok` is true. Lexical failures can leave a partial token list without an end
token; parser descent does not begin after lexical failure.

Maps and lists follow existing Kelorin reference identity and mutation semantics.
The report is caller-owned data, not an immutable or tamper-proof object. Do not
mutate node references while another consumer is reading them. Serialization and
external tree validation are future, separate contracts.

## Positions and common node fields

Token records retain `kind`, `text`, `line`, and `column` and now also include
`offset`, `end_offset`, `end_line`, and `end_column`. String `text` contains the
decoded value; offsets cover the original quoted spelling, including escapes.

Offsets are zero-based UTF-8 byte offsets. Lines and byte columns are one-based.
Spans are half-open: the end points immediately after the represented source.
A line feed advances the line; carriage returns are handled as whitespace, with
CRLF becoming one line transition. These are byte columns, not display-cell or
Unicode-character indices.

Every node has `kind`, the eight position/token-range fields below, and its
kind-specific fields. Source identity is inherited from the enclosing report.

- `first_token`, `last_token`: inclusive token indices.
- `offset`, `end_offset`: half-open byte interval.
- `line`, `column`, `end_line`, `end_column`: source coordinates.

Ordinary node spans include their delimiters and exclude surrounding trivia.
The module covers the complete source, including leading/trailing comments and
whitespace, and includes the end token in its token range. Exported declarations
include the `export` keyword. Group nodes preserve parentheses. Comments and
whitespace remain recoverable from the original source through spans, but are not
retained as separate trivia nodes; a lossless formatter is not yet delivered.

## Retained node schema

Node-valued fields contain integer indices, not recursively nested map objects.
Optional children use `-1`. Lists of children contain node indices.

| Kind | Additional fields |
| --- | --- |
| `module` | `items`: declarations/statements in source order |
| `import` | `path`: decoded relative path; `alias`: local name |
| `function` | `name`, `parameters`: parameter nodes; `body`: block node |
| `parameter` | `name` |
| `binding` | `name`, `mutable`: boolean; `initializer`: node or `-1` |
| `block` | `items` |
| `if` | `condition`, `then`, `otherwise`: node or `-1` |
| `while` | `condition`, `body` |
| `for` | `initializer`, `condition`, `step`: node or `-1`; `body` |
| `break`, `continue` | No additional kind-specific fields |
| `return` | `value`: node or `-1` |
| `expression` | `value` |
| `empty` | No additional kind-specific fields |
| `integer` | `text`: decimal spelling; exact minimum signed literal is normalized |
| `float` | `text`: literal spelling, checked against the finite range |
| `text` | `value`: decoded string |
| `boolean` | `value`: boolean |
| `name` | `name` |
| `list` | `elements` |
| `map` | `elements`: key and value nodes, alternating in source order |
| `group` | `value` |
| `unary` | `operator`, `operand` |
| `binary` | `operator`, `left`, `right` |
| `assign` | `name`, `value` |
| `call` | `object`: callee node; `arguments` |
| `member` | `object`, `name` |
| `index` | `object`, `index` |

Nodes returned from the declaration parser additionally carry `exported`.
Only top-level functions and bindings may set it to true. Parameter and nested
expression nodes do not have this field. Consumers must consult the kind contract
rather than assume all maps share every field.

## Grammar and compatibility

The parser preserves the current grammar and its evaluation structure:
assignment is right-associative; binary operators are left-associative within a
precedence level; postfix call/member/index binds most tightly; unary operators
precede binary operators. Logical operators remain distinct in the tree so later
lowering can preserve short-circuit semantics. Parsing itself performs no evaluation.

Precedence from lowest to highest is assignment, `||`, `&&`, equality, comparison,
addition/subtraction, multiplication/division/remainder, unary, and postfix.
Assignment accepts a bare name only. Index/member assignment, grouped assignment
targets, trailing commas, and future type syntax are not
silently added to the language.

The parser checks duplicate parameters, parameter/call/list limits, integer range,
return context, import/export placement, and lexical import-path shape. It retains
nested functions and nearest-`if` association for `else`. The exact unary spelling
`-9223372036854775808` follows the trusted frontend's special case. A positive
magnitude outside the signed range is rejected without overflowing during checking.

Import existence, canonicalization, cycles, module graphs, binding resolution,
export availability, and runtime value behavior remain outside this parser. A
syntactically valid import of a missing file is therefore accepted here, while the
active compiler correctly rejects it during module resolution. No cross-component
parity claim ignores that distinction.

## Diagnostics and recovery

Every diagnostic contains `code`, `message`, `path`, `severity` (`error`), and the
six source-span coordinates. Messages are English; consumers should use stable
codes rather than parse message text. A grammar entry emits one diagnostic; its
callers propagate failure without adding a cascade for that same entry.

| Code | Cause |
| --- | --- |
| `expected_token` | Missing delimiter, name, keyword, or terminator |
| `expected_expression` | Missing or invalid expression start |
| `integer_range` | Unsupported integer magnitude |
| `float_range` | Float literal outside the finite range |
| `duplicate_parameter` | Repeated parameter name |
| `parameter_limit`, `element_limit` | Parameter, call-argument, or list-element boundary |
| `return_scope`, `loop_scope`, `import_scope`, `export_scope` | Invalid declaration/control context |
| `export_declaration` | Export applied to an unsupported declaration kind |
| `import_path` | Invalid lexical form of a relative `.kn` import |
| `nesting_limit`, `node_limit` | Terminal parser budget boundary |
| `source_limit`, `token_limit` | Lexical input/token budget boundary |
| `character`, `escape`, `string`, `line_break` | Retained lexical failure codes |

After an ordinary syntax error, recovery scans from the failed module item's start,
balancing braces until a top-level semicolon, a completed brace-delimited item, or
end of source. It always advances. Recovery is deliberately coarse: it does not
attempt to repair nested syntax, infer missing braces, or preserve every subsequent
item in a broken function. At most eight syntax diagnostics are recorded. Lexical
failure stops before parsing; resource-limit failures stop recovery. No successful
module root is exposed after recovery.

## Resource profile

| Resource | Current component ceiling |
| --- | --- |
| Source | 16 KiB |
| Tokens | 2,048 including the end token |
| Retained nodes | 512 including the module node |
| Recursive grammar entries | 32; not equivalent to 32 parentheses |
| Syntax diagnostics | 8 |
| Function parameters | 64 |
| Call arguments | 64 |
| List literal elements | 256 |
| Map literal entries | 128 |

The existing VM instruction, allocation, scope, and call limits still apply and
can fail earlier on expensive inputs. The component ceilings are not a guarantee
that every input below them fits all runtime budgets. The 512-node ceiling was
selected and exercised without increasing the VM's execution allowance. Boundary
workloads run in fresh VM contexts so independent tests do not accumulate a shared
execution budget.

These are development-component limits. This parser is not yet capable of parsing
and rebuilding the complete compiler source tree. Capacity growth must be supported
by profiling, better data representation, incremental work, and regression evidence,
not by disguising runtime failures or claiming self-hosting from filenames.

## Implementation and acceptance

- `diagnostics.kn`: stable structured diagnostics and position records.
- `lexer.kn`: scanning, compatible result API, and full source spans.
- `syntax.kn`: node storage, parser state, decimal range checks, and recovery.
- `expressions.kn`: precedence, unary/postfix, lists, and assignment.
- `parser.kn`: declarations, control flow, scopes, and complete reports.
- `parser_tests.kn`, `parser_errors.kn`, `parser_limits.kn`,
  `parser_capacity.kn`, `parser_sequences.kn`: focused acceptance workloads.
- `tests.kn`: fast local-project smoke test; `lexer_tests.kn`: retained lexical suite.
- `tests/selfhost.sh`: ten isolated source/bytecode acceptance workloads.
- `compiler/rust/syntax_acceptance.rs`: independent bootstrap acceptance comparison
  for 145 inputs plus explicit no-resolution/no-execution checks.

```sh
make test
make test-reference
./build/kelorin project test compiler/selfhost
./build/kelorin run examples/syntax/main.kn
```

The comparison corpus includes precedence pairs, malformed syntax, contextual
restrictions, integer boundaries, and character-deletion mutations. Structural
assertions separately check node shape and byte spans. It is bounded regression
evidence, not exhaustive equivalence or proof of the absence of defects.

## Next implementation boundary

Build a Kelorin-authored semantic model over this syntax representation: lexical
scopes, symbol declarations, name lookup, captured bindings, and explicit module
interfaces. Preserve current dynamic behavior unless a separately reviewed language
change introduces static types. Follow with a verified intermediate representation,
lowering, code generation, and repeated compiler-generation checks. The Rust
bootstrap remains the trusted executable until those gates are demonstrated.
