# Kelorin Language Specification

© Orbis Elite, Inc.

Status: experimental language definition for the bytecode execution paths. Syntax and semantics may change before a stable release. The separate [native value profile 3](docs/native-backend.md) supports a documented subset with stricter module, signature, and value rules; its resource policy is specified separately.

## 1. Source files and execution

Kelorin source files use the `.kn` extension and contain UTF-8 text without NUL bytes. The bytecode runtime evaluates declarations and statements in source order. A program may define `fn main() { ... }`; if present, that function is called after top-level statements. Otherwise, top-level statements execute directly.

## 2. Lexical rules

Identifiers begin with an ASCII letter or underscore and continue with ASCII letters, digits, or underscores. Keywords are `fn`, `let`, `var`, `if`, `else`, `while`, `return`, `true`, `false`, `import`, `as`, and `export`. Whitespace separates tokens. `//` begins a comment that continues to the end of its line. Strings use double quotes and support `\\`, `\"`, `\n`, `\r`, and `\t` escapes. Integers are decimal whole numbers.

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
             | "return" expression? ";"
             | expression ";" | ";" ;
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
primary      = integer | string | "true" | "false" | identifier
             | "[" arguments? "]"
             | "(" expression ")" ;
```

## 4. Values and types

The runtime has integer, boolean, string, unit, function, module, list, map, result, and byte-buffer values. `true` and `false` are booleans. A function that reaches its closing brace returns unit. A bare `return;` also returns unit. `print(value)` writes the value followed by a newline and returns unit. Functions may be bound, passed, and returned; they capture their lexical environment. Function declarations become visible when executed, not through declaration hoisting.

There are no implicit conversions. Conditions require booleans. `+` accepts two integers or two strings. Other arithmetic operators require integers. Comparisons require integers; equality accepts values of the same type. Functions have fixed positional parameters, lexical scope, and no overloads. The initial subset does not implement static type declarations or type inference; unsupported or type-invalid operations produce runtime diagnostics.

## 5. Bindings and scope

`let` creates an immutable binding and `var` creates a mutable binding. An initializer is optional; an uninitialized binding has unit value. Assignment updates an existing mutable binding in the nearest enclosing scope. Assignment to an immutable or unknown name is an error. Blocks create lexical scopes. Function parameters and local declarations are scoped to the function call.

## 6. Evaluation and control flow

Expressions evaluate left to right. Arithmetic and comparisons bind more tightly than equality, then `&&`, then `||`; unary operators bind more tightly than multiplication. Parentheses override precedence. `&&` and `||` short-circuit and require booleans. Division truncates toward zero; division or remainder by zero is an error. Integers are signed 64-bit values. Overflow, including negation of the minimum value and minimum-value division or remainder by negative one, is an error. The minimum negative integer is accepted as a signed literal.

`if` and `while` conditions must evaluate to booleans. `return` exits the current function. Returning outside a function is an error. Calling an unknown function, passing the wrong argument count, or using a non-function value as a callee is an error. The initial language subset has no concurrency, exceptions, or foreign-function interface.

## 7. Diagnostics

Lexical, syntax, and runtime errors report the source file, line, and column where available. A failed program exits with a non-zero status and a concise diagnostic on standard error.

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

The native compiler emits bytecode format 4, identified by `KELBC004`. Source execution and saved-bytecode execution share one VM. The bytecode format is experimental; older artifacts must be rebuilt. `check` validates syntax only, not all runtime names or operand types. File output is created exclusively and never intentionally overwrites an existing path.

Static types, concurrency, a general standard library, native machine-code output, and self-hosting remain unimplemented. Memory and execution limits are specified in `COMPILER_DESIGN.md`. Syntax-depth limits reject excessively nested input. The small thumbnail renderer does not imply language-level support for all international identifiers.

## 10. Modules and public declarations

Version 0.1.2 introduces `import "path.kn" as alias;`, `export fn`, `export let`,
and `export var`. Qualified member access uses `alias.member`. The normative
[module contract](docs/modules.md) defines visibility, resolution, initialization,
limits, bytecode compatibility, and diagnostics. These keywords are reserved.

## 11. Data values and indexing

Compiler 0.2.0 supports mutable reference lists and text-key maps. List literals
use brackets; postfix indexing reads lists, maps, or text scalars. Equality for
collections is identity equality. `let` protects the binding, not the object.
The normative [data contract](docs/collections.md) defines mutation, Unicode,
resource bounds, built-ins, and the reusable source library.

## 12. Operation results and bytes

Compiler 0.3.0 adds immutable result envelopes and byte buffers without new
keywords. Result equality compares identity; byte equality compares contents.
`length` and indexing accept bytes, with byte rather than scalar offsets.
Expected file and decoding failures return explicit results. Type/arity errors
and resource limits remain fatal diagnostics. The normative contracts are in
[Results, Bytes, and File Access](docs/results-and-files.md).


## Native file and argument services in 0.13.0

The builtin inventory now contains 47 entries. `process_arguments()` returns a
fresh list excluding the executable name. `file_write_parts(path, parts)` publishes
the exact concatenation of text fragments to a new destination, bounded to 8 MiB.
`path_canonical(path)` resolves an existing path into a result containing canonical
text. Source and bytecode commands accept application arguments after `--`.
Host services also include `env_get`, stdio byte I/O, `clock_now_ms`, `sleep_ms`,
and blocking TCP byte builtins.

Native profile 3 additionally implements regular-file reads and staged text/byte
writes. Native and VM read/write ceilings and failure contracts are not identical.
See [native file contracts](docs/native-files.md) for exact behavior and errors, and
[native self-hosting](docs/native-selfhosting.md) for the standalone `.kn` compiler.
