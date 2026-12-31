# Local Projects

© Orbis Elite, Inc.

Compiler 0.3.0 adds an offline project workflow. No account, network, dependency
registry, shell-command hook, or external project framework is involved.

## Create and exercise a project

From the Kelorin distribution root, select a new directory:

```sh
./build/kelorin init sample
./build/kelorin project check sample
./build/kelorin project run sample
./build/kelorin project test sample
./build/kelorin project build sample -o program.kbc
./build/kelorin execute sample/program.kbc
```

`init` creates exactly three files: `kelorin.project`, `main.kn`, and `tests.kn`.
After a project lists files in `kelorin.lock`, `kelorin project lock` refreshes
digests and `kelorin package verify` checks them. See [package lock](package-lock.md).
The source entry exports a greeting and prints it from `main`. The test entry
imports that public function, asserts its result, and prints `Project tests passed`.
Developers may freely edit or remove generated explanatory comments.

The initialization destination must not already exist, including as a symbolic
link. Parent directories must already exist. The command never merges into an
existing project. If creation fails partway through, it reports failure and a
partial new directory may remain; inspect it before removal or retry. There is
no automatic deletion of a path that could now contain user files.

## Descriptor format 1

```text
# KELORIN | Local project descriptor
# © Orbis Elite, Inc.
format = 1
entry = main.kn
test = tests.kn
```

All three keys are required exactly once. Unknown fields and unsupported versions
fail. Blank lines and full-line `#` comments are allowed. Leading/trailing spaces
or tabs and CRLF line endings are accepted. Values are unquoted; internal spaces
in a relative filename are allowed. Inline comments, escaping, interpolation,
and environment expansion are not implemented.

Descriptors use UTF-8 without NUL, are limited to 4,096 bytes, and use `/` in paths.
Source paths must be nonempty relative `.kn` paths, at most 1,024 bytes, without
empty, `.` or `..` segments, backslashes, drive separators, or control characters.
These restrictions keep manifest entries predictable. Imported modules still use
the language's relative resolution rules; symlinks and imports can refer outside
the project. This descriptor is not an access-control boundary.

## Command contracts

| Command | Behavior |
| --- | --- |
| `project check directory` | Parse/resolve both entry and test sources; execute neither |
| `project run directory` | Run the entry source, including its entry-module main |
| `project test directory` | Run the test source; assertions and diagnostics determine success |
| `project build directory -o output.kbc` | Compile the entry and reachable modules to one new bytecode output |
| `project native directory -o output` | Compile the entry through native value profile 3 on the supported host |

Each command changes its own process working directory to the selected project.
File APIs therefore resolve relative paths there. The output path for project
build is also relative to that project unless absolute. Existing output is
preserved; choose a fresh filename for another build. The entry and test programs
are compiled with independent compilation budgets during project check.

Project test runs one declared `.kn` test entry. It does not discover tests, provide
fixtures or isolation, run shell commands, or collect coverage. Import test modules
explicitly. A failing assertion exits nonzero. A syntax-only project check does
not establish successful execution.

Saved bytecode embeds reachable source modules, but not external data files.
Direct `execute` uses the invoking directory, so run it from the project when the
program uses relative data paths. Network dependency resolution, lockfiles,
package publishing, automatic updates, and build caching remain future work.
The separate [native profile](native-backend.md) has stricter language and
platform limits and does not replace the bytecode project workflow. The CLI rejects unsupported commands instead of pretending they ran.

## Included application

```sh
./build/kelorin project check examples/project
./build/kelorin project run examples/project
./build/kelorin project test examples/project
```

Expected application output:

```text
Kelorin local project
3
```

The example reads `input.txt` through the `.kn` file library, handles operation
results explicitly, and includes a real test entry. It performs no writes and can
be run repeatedly. Keep its data file alongside its project descriptor.

## Native project example

```sh
./build/kelorin project native examples/native/modules -o program
./examples/native/modules/program
```

Use an unused output name. The command builds the descriptor entry, not its test
entry. Existing destinations are preserved. To validate assertions in the
example through the ordinary runtime, run
`./build/kelorin project test examples/native/modules`. Native helpers currently
accept and return integers only; see the native contract before migrating a
broader bytecode project.
