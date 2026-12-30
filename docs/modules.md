# Modules

© Orbis Elite, Inc.

Available in Kelorin 0.1.2. A source file is a module with its own bindings.
Modules compose local programs without a network service or package registry.

## Import and export

```text
// text.kn
let prefix = "Hello, ";
export fn greeting(name) { return prefix + name; }
export let language = "Kelorin";
```

```text
// main.kn
import "text.kn" as text;
fn main() { print(text.greeting("世界")); }
```

`import "path.kn" as alias;` creates an immutable module binding. Imports and
exports are allowed only at module top level, never inside a function, block,
conditional, or loop. Imports may appear between ordinary top-level declarations;
their position determines initialization order. `import`, `as`, and `export` are
reserved words in this release.

Declarations are private unless prefixed with `export`. Functions, immutable
bindings, and mutable bindings may be exported. `module.name` reads an exported
binding; it does not search private names or built-ins. Functions retain their
module's lexical environment when passed to another module. Module values can be
passed, compared by identity, and re-exported through an exported binding.
`type_of(module)` returns `module`; `print(module)` writes `<module>`.

An exported mutable binding is read live on every member access. An importing
module cannot assign through member syntax. Mutation must be performed inside
the defining module, for example through an exported function. Copying a member
into a `let` captures its current value. Collection values share a mutable
object, so copying or exporting them does not create a deep-frozen snapshot. Local names in different modules do not
collide. Duplicate aliases or bindings within one scope fail during execution,
as do missing/private members. `check` reports these mistakes in advance when
they are certain; see [checking](checking.md).

## Resolution and initialization

- Paths resolve relative to the importing source file, independently of the
  process working directory. Use `/` separators and an explicit `.kn` suffix.
- Absolute paths, drive-qualified paths, and backslash separators are rejected.
  `.` and `..` segments are permitted; this is local resolution, not a sandbox.
- The compiler resolves the graph in source order. It rejects a missing file,
  malformed dependency, or cyclic import before running any program instruction.
- On the verified POSIX host, canonical paths also resolve symbolic links so the
  same file is compiled once. The native drive-based path branch uses full-path
  normalization; case aliases and filesystem links still need target acceptance.
  Hard links are not unified by file identity.
- Each module initializes once, when its first import executes. Later imports
  reuse its environment. A diamond dependency therefore shares state.
- Only the entry module's `main` is invoked automatically. Imported `main`
  functions are ordinary private declarations unless explicitly exported.
- Initialization follows declaration order. Access before a declaration has
  executed fails; this release does not hoist declarations.

## Bytecode and diagnostics

Compilation embeds all reachable module instructions in one `.kbc` file. Execution
requires the matching runtime but no source files. Format 4 (`KELBC004`) retains module
records and per-instruction module identity and adds collection operations.
Recompile older bytecode; formats 1-3 are not accepted by this runtime. Compilation never overwrites an existing output.

Diagnostics carry the originating file, line, and column for both direct source
execution and saved bytecode. This development format stores canonical source
paths, so bytecode may contain local directory names. Repeated builds with the
same sources at the same paths produce identical bytes; relocation-independent
build reproducibility is not yet provided.

The limit is 64 modules including the entry file, with a 4 MiB source limit per
file. All modules share the applicable 128 MiB allocation-work budget, instruction,
constant, function, call-depth, and execution limits. See the compiler design.
These limits bound this bootstrap; they are not a security boundary.

## Run the example

From the project root:

```sh
make
./build/kelorin run examples/modules/main.kn
```

Expected output:

```text
Hello, 世界
module
```

Run `make test` to include the module suite. It covers isolation, public members,
shared initialization, relative paths, import cycles, invalid syntax, limits,
source-free bytecode, deterministic output, and source/bytecode diagnostic parity.
Target-device execution remains required before marking a platform supported.
