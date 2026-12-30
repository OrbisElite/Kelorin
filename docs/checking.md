# Checking Programs

© Orbis Elite, Inc.

`kelorin check` compiles a program and every module it imports, then looks for
names, members, and calls that cannot work. Nothing is executed.

```sh
./build/kelorin check program.kn
./build/kelorin --compiler=kelorin check program.kn
./build/kelorin project check directory
./build/kelorin native check program.kn
```

The language server publishes the same findings while a file is edited.

## The promise

An error is reported only where evaluating the expression would always fail.
Kelorin resolves names while a program runs, so many unusual programs are valid:
a closure can use a binding declared later, a branch can declare a name, and a
function can be replaced by another one. When any path could work, `check` says
nothing. A clean check therefore does not prove that a program is correct.

An error does not mean that the program must fail. The mistake may sit in a
function that is never called. `run` and `compile` do not use this analysis and
accept such a program as before.

## Findings

| Code | Severity | Meaning |
| --- | --- | --- |
| `unresolved_name` | error | No declaration can supply this name here |
| `immutable_write` | error | Every binding this assignment can find is immutable |
| `missing_export` | error | The module does not export this member |
| `arity` | error | No function this call can reach accepts this many arguments |
| `duplicate_binding` | error | The name always exists in this scope already |
| `unused_binding` | warning | A local binding or function is never read |
| `unused_import` | warning | A module alias is never read |
| `unreachable_code` | warning | No path leads to these statements |
| `finding_limit` | warning | More findings exist in this file than are shown |

Names that begin with `_` are never reported as unused. Parameters and
module-level bindings are not reported either.

An unknown name or member may come with a suggestion, `did you mean 'count'?`,
when a visible name differs by a few characters.

One `unreachable_code` warning covers the rest of its block. Names inside such
code are still checked.

## What counts as certain

- **Names.** Within one function the analysis follows every path, so a use before
  the only declaration is an error. For enclosing functions and modules it knows
  what existed when the inner function was created. Anything declared there
  later might exist by the time of a call, and is accepted.
- **Calls.** The callee must be a builtin, a function declaration, or a `let`
  binding or exported member that leads to one. Values from `var` bindings,
  parameters, collections, and call results are never judged.
- **Members.** The object must certainly be a module. Modules that are exported
  again by another module are followed.
- **Conditions.** `if (false)` counts as a branch that may run.

## Output

Text output is one line per finding on standard error:

```text
/work/main.kn:3:11: error: undefined name 'cuont'; did you mean 'count'?
/work/main.kn:5:9: warning: 'idle' is never used
```

`--diagnostic-format=json` prints one object. It contains `severity`, `path`,
`line`, `column`, `end_line`, `end_column`, `code`, and `message`. Several
findings are combined in one object with the code `diagnostic_aggregate`, and are
listed in `related`. Lines and columns start at one, columns count bytes, and the
end is the first position after the text.

Findings are ordered by module, with the checked file first, and then by position.
Each file shows at most 100, and errors are kept before warnings.

The exit status is 1 when there is at least one error. Warnings alone leave it at 0.

A syntax error or an import that cannot be loaded stops compilation. It is then
the only finding for that program.

## Commands

`project check` checks the entry and the test program and reports findings in
shared modules once.

`--compiler=kelorin` first compiles with the Kelorin-authored compiler, which has
its own limits, and then runs the same analysis.

`native check` keeps the stricter rules of the native compiler and adds only the
warnings. Native output accepts calls to functions that are declared later in a
module, so an error about bytecode execution would be wrong there.

## Language server

Errors have severity 1 and warnings severity 2. Imports resolve from the location
of the document, and open documents replace their saved files. Findings in an
imported module appear when that module is open. If an import cannot be compiled,
the importing document shows the reason at that import.

## Implementation

`compiler/rust/bindings.rs` finds the declarations each name can reach, using the
scopes proved by `compiler/rust/scopes.rs`. `compiler/rust/check.rs` turns the
result into findings. Both read bytecode from the bootstrap frontend, which also
records where statements begin and end.

`tests/check.sh` covers every code together with programs that must stay silent.
The engine tests also generate random programs, stop each one at the place of
every reported error, and require the original program to fail exactly there.
`KELORIN_CHECK_PROGRAMS` sets how many programs are generated.
