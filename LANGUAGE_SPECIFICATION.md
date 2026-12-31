# Kelorin Language Specification

© Orbis Elite, Inc.

Status: experimental language definition for the bytecode execution paths. Syntax and semantics may change before a stable release. The separate [native value profile 3](docs/native-backend.md) supports a documented subset with stricter module, signature, and value rules; its resource policy is specified separately.

## 1. Source files and execution

Kelorin source files use the `.kn` extension and contain UTF-8 text without NUL bytes. The bytecode runtime evaluates declarations and statements in source order. A program may define `fn main() { ... }`; if present, that function is called after top-level statements. Otherwise, top-level statements execute directly.

## 2. Lexical rules

Identifiers begin with an ASCII letter or underscore and continue with ASCII letters, digits, or underscores. Keywords are `fn`, `let`, `var`, `if`, `else`, `while`, `for`, `break`, `continue`, `return`, `true`, `false`, `import`, `as`, and `export`. Whitespace separates tokens. `//` begins a comment that continues to the end of its line. Strings use double quotes and support `\\`, `\"`, `\n`, `\r`, and `\t` escapes. Integers are decimal whole numbers. A float literal has a fraction, an exponent, or both, each with at least one digit: `1.5`, `2e10`, `2.5e-3`.

## 3. Grammar

The grammar below describes the supported subset. Semicolons terminate declarations and simple statements. A semicolon is optional after a block.

```text
program      = module_item* ;
module_item  = import | "export" (function | binding) | declaration ;
import       = "import" string "as" identifier ";" ;
declaration  = function | binding | statement ;
function     = "fn" identifier "(" parameters? ")" block ;
parameters   = identifier ("," identifier)* ;
binding      = ("let" | "var") identifier ("=" expression)? ";" ;
statement    = block | "if" "(" expression ")" declaration ("else" declaration)?
             | "while" "(" expression ")" declaration
             | "for" "(" for_start expression? ";" expression? ")" declaration
             | "break" ";" | "continue" ";"
             | "return" expression? ";"
             | expression ";" | ";" ;
for_start    = binding | expression ";" | ";" ;
block        = "{" declaration* "}" ;
expression   = assignment ;
assignment   = identifier "=" assignment | logic_or ;
logic_or     = logic_and ("||" logic_and)* ;
logic_and    = equality ("&&" equality)* ;
equality     = comparison (("==" | "!=") comparison)* ;
comparison   = term (("<" | "<=" | ">" | ">=") term)* ;
term         = factor (("+" | "-") factor)* ;
factor       = unary (("*" | "/" | "%") unary)* ;
unary        = ("!" | "-") unary | call ;
call         = primary ("(" arguments? ")" | "." identifier
             | "[" expression "]")* ;
arguments    = expression ("," expression)* ;
primary      = integer | float | string | "true" | "false" | identifier
             | "[" arguments? "]"
             | "{" (entry ("," entry)*)? "}"
             | "(" expression ")" ;
entry        = expression ":" expression ;
```

## 4. Values and types

The runtime has integer, float, boolean, string, unit, function, module, list, map, result, and byte-buffer values. `true` and `false` are booleans. A function that reaches its closing brace returns unit. A bare `return;` also returns unit. `print(value)` writes the value followed by a newline and returns unit. Functions may be bound, passed, and returned; they capture their lexical environment. Function declarations become visible when executed, not through declaration hoisting.

There are no implicit conversions; `to_text` and `to_integer` convert explicitly. Conditions require booleans. `+` accepts two integers, two floats, or two strings. Other arithmetic operators and ordering comparisons accept two integers or two floats; mixing the two is an error, and `float(n)` or `float_truncate(x)` converts explicitly. Equality accepts values of the same type. Functions have fixed positional parameters, lexical scope, and no overloads. The initial subset does not implement static type declarations or type inference; unsupported or type-invalid operations produce runtime diagnostics.

## 5. Bindings and scope

`let` creates an immutable binding and `var` creates a mutable binding. An initializer is optional; an uninitialized binding has unit value. Assignment updates an existing mutable binding in the nearest enclosing scope. Assignment to an immutable or unknown name is an error. Blocks create lexical scopes. Function parameters and local declarations are scoped to the function call.

## 6. Evaluation and control flow

Expressions evaluate left to right. Arithmetic and comparisons bind more tightly than equality, then `&&`, then `||`; unary operators bind more tightly than multiplication. Parentheses override precedence. `&&` and `||` short-circuit and require booleans. Division truncates toward zero; division or remainder by zero is an error. Integers are signed 64-bit values. Overflow, including negation of the minimum value and minimum-value division or remainder by negative one, is an error. The minimum negative integer is accepted as a signed literal.

Floats are IEEE 754 binary64 values and are always finite. An operation whose result would be infinite stops with `float overflow`, and division or remainder by zero is an error, so infinities and NaN never enter a program. Results too small to represent round to zero. `-0.0` equals `0.0`. The remainder takes the sign of the left operand. A float prints with the fewest correctly rounded digits that read back as the same value; it always shows a fraction, or an exponent from `1e16` upward and below `0.0001`.

`if`, `while`, and `for` conditions must evaluate to booleans.

`for (start; condition; step) body` runs `start` once, then repeats: test `condition`, run `body`, evaluate `step`. Every clause is optional, and an absent condition is true. A binding in `start` belongs to one scope that covers the whole loop and ends with it; it is the same binding in every iteration, so a function that captures it observes later updates. Bind a fresh `let` inside the body to capture one iteration's value.

`break` leaves the nearest enclosing loop. `continue` starts its next iteration; in a `for` loop the step still runs first. Both close the block scopes they leave. Using either outside a loop is a compile-time error, and neither can cross a function boundary.

`return` exits the current function. Returning outside a function is an error. Calling an unknown function, passing the wrong argument count, or using a non-function value as a callee is an error. The initial language subset has no concurrency, exceptions, or foreign-function interface.

## 7. Diagnostics

Lexical, syntax, and runtime errors report the source file, line, and column where available. A failed program exits with a non-zero status and a concise diagnostic on standard error.

`check` reports undefined names, assignments to immutable bindings, missing module members, wrong argument counts, and duplicate declarations without running the program, but only where evaluation would always fail. It also warns about unused local bindings, unused imports, and unreachable statements; warnings do not change the exit status. These reports do not change which programs `run` and `compile` accept. See [checking](docs/checking.md).

## 8. Example

```kn
fn twice(value) {
    return value * 2;
}

fn main() {
    let answer = twice(21);
    print("The answer is:");
    print(answer);
}
```

Expected output:

```text
The answer is:
42
```

## 9. Native bootstrap limits

The native compiler emits bytecode format 4, identified by `KELBC004`. Source execution and saved-bytecode execution share one VM. The bytecode format is experimental; older artifacts must be rebuilt. `check` validates syntax and names that can never work; it does not prove operand types or every runtime name. File output is created exclusively and never intentionally overwrites an existing path.

Static types, parallel execution on several cores, a general standard library, native machine-code output, and self-hosting remain unimplemented. Memory and execution limits are specified in `COMPILER_DESIGN.md`. Syntax-depth limits reject excessively nested input. The small thumbnail renderer does not imply language-level support for all international identifiers.

## 10. Modules and public declarations

Version 0.1.2 introduces `import "path.kn" as alias;`, `export fn`, `export let`,
and `export var`. Qualified member access uses `alias.member`. The normative
[module contract](docs/modules.md) defines visibility, resolution, initialization,
limits, bytecode compatibility, and diagnostics. These keywords are reserved.

## 11. Data values and indexing

Compiler 0.2.0 supports mutable reference lists and text-key maps. List literals
use brackets; postfix indexing reads lists, maps, or text scalars. A map literal
is written `{"name": value}`. Keys are expressions that must produce text, so
`{name: 1}` uses the value of `name`. Entries evaluate left to right, a repeated
key keeps its first position and its last value, and one literal holds at most
128 entries. A `{` that begins a statement always opens a block. Equality for
collections is identity equality. `let` protects the binding, not the object.
The normative [data contract](docs/collections.md) defines mutation, Unicode,
resource bounds, built-ins, and the reusable source library.

A list or map holds at most 16,777,216 entries, and one text or byte value at most
64 MiB. The VM and native output enforce the same ceilings. One text literal in
source code is limited to 65,536 bytes. Values that a program can no longer reach
are reclaimed automatically, including cycles; when that happens is unspecified.

## 12. Operation results and bytes

Compiler 0.3.0 adds immutable result envelopes and byte buffers without new
keywords. Result equality compares identity; byte equality compares contents.
`length` and indexing accept bytes, with byte rather than scalar offsets.
Expected file and decoding failures return explicit results. Type/arity errors
and resource limits remain fatal diagnostics. The normative contracts are in
[Results, Bytes, and File Access](docs/results-and-files.md).


## Native file and argument services in 0.13.0

The builtin inventory now contains 67 entries. `process_arguments()` returns a
fresh list excluding the executable name. `file_write_parts(path, parts)` publishes
the exact concatenation of text fragments to a new destination, bounded to 64 MiB.
`path_canonical(path)` resolves an existing path into a result containing canonical
text. Source and bytecode commands accept application arguments after `--`.
Host services also include `env_get`, stdio byte I/O, `clock_now_ms`, `sleep_ms`,
and TCP byte
builtins. Encrypted connections are specified in [TLS and HTTPS](docs/tls.md).
Cooperative tasks and deadlines are specified in
[Tasks and Timeouts](docs/concurrency.md).

Native profile 3 additionally implements regular-file reads and staged text/byte
writes. Native and VM read/write ceilings and failure contracts are not identical.
See [native file contracts](docs/native-files.md) for exact behavior and errors, and
[native self-hosting](docs/native-selfhosting.md) for the standalone `.kn` compiler.
