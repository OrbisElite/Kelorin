# Build and Verify Kelorin

© Orbis Elite, Inc.

## Requirements

The active host bootstrap requires a compatible `rustc` **1.75** or newer and a
native linker. `make engine` builds only that engine. `make test` also requires a
C11 compiler for the portable preview renderer and POSIX shell tools for the
acceptance scripts. The optional `make test-reference` additionally builds the
preserved reference language engine under `bootstrap/`.

This tree pins toolchain **1.101.0** in `rust-toolchain.toml`. Full Make
acceptance passes with it on the Intel Mac host. Release 0.13.0 was accepted on
minimum **1.75.0** and on **1.99.1**. Verified compiler versions and target limits are recorded in
`bootstrap-migration.md` and `native-acceptance.md`.

## Initial setup on the owner's development Mac

Confirm the bootstrap toolchain is on `PATH`:

```sh
rustc --version
cargo --version
```

If either command is missing, install a host bootstrap toolchain that provides
`rustc` and `cargo`, then load its environment into the current shell (commonly
`. "$HOME/.cargo/env"`). Install the pinned release toolchain so the project pin
selects **1.101.0**. Keep the toolchain version in acceptance logs. Upgrade the pin
only after full acceptance. A compiler update is not itself evidence that Kelorin
passes its tests on that compiler.

The native linker must be available on the host. Use the host platform’s standard
developer command-line tools if the linker is missing.

## Verify a fresh source package

Retain the preceding working folder and extract the new archive into a separate
directory. Select the directory containing `Cargo.toml`, `Makefile`, `compiler`,
and `examples`, not its parent directory and not the old extracted copy.

```sh
(
set -eu
cd /path/to/extracted/Kelorin
rustc --version
make test
make test-reference
./build/kelorin --version
./build/kelorin project run examples/project
./build/kelorin project test examples/project
./build/kelorin project test compiler/selfhost
)
```

Replace `/path/to/extracted/Kelorin` with the folder that contains `Makefile`,
`compiler/`, and `examples/`. The expected version line is
`Kelorin 0.13.0 — host bootstrap — bytecode 4`.
Pinned-toolchain Intel Mac acceptance for 0.13.0 is recorded in
`native-acceptance.md`. The final examples print:

```text
Kelorin local project
3
Project tests passed
Self-hosting lexer, parser, semantic, IR, and bytecode project tests passed.
```

The subshell stops on a failed command. Preserve the complete diagnostic output;
do not remove a failing test or ignore an error to continue the release process.
A missing `rustc` means the toolchain is unavailable on the current PATH; load
the installed environment into the shell and retry. Do not combine `make` and a
Kelorin invocation as arguments to one command.

## Other build environments

The host bootstrap can also be built with the project’s offline locked package
workflow (no external crates):

```sh
cargo build --offline --locked --release --target-dir build/cargo
cargo test --offline --locked --target-dir build/cargo
```

The executable is `build/cargo/release/kelorin`, with the host executable suffix
where applicable. Those unit tests do not replace the full shell-based
acceptance suites. Desktop adapters retain their own build, registration, and
visible-behavior acceptance procedures.

These instructions do not assert tested coverage for every desktop host or
mobile target. Record native acceptance before marking a target supported.

## IR component acceptance

From the extracted project root, run the complete suites followed by the example:

```sh
make test
make test-reference
./build/kelorin --version
./build/kelorin project test compiler/selfhost
./build/kelorin run examples/ir/main.kn
```

The IR example prints `Kelorin-authored verified IR`, `2`, `answer`, and `load`
on separate lines. `make test` includes the IR workloads and native execution
adapter. This does not change the compiler's active frontend or install a new
native file icon. Preserve the complete diagnostic output if a command fails.

## Select the Kelorin-authored compiler

```sh
./build/kelorin --compiler=kelorin run examples/compiler/main.kn
./build/kelorin --compiler=kelorin project test examples/project
```

The example prints `Kelorin-authored compilation`, `Hello, 世界`, and `3` on
separate lines. Full `make test` includes this path. No separate installation is
required. See [compiler contract](kelorin-compiler.md) for ownership and limits.

## Compiler generation acceptance

`make test` includes the new generation suite. Run `make test-selfhost` to repeat
only that suite. To inspect generation progress without writing an artifact:

```sh
./build/kelorin selfhost verify compiler/selfhost
```

The final two comparisons must report byte-for-byte matches. For artifact
creation, saved-seed rebuilding, and source/project selection, follow
[compiler generations](compiler-generations.md). Keep the previous extracted
folder until the new package passes target-device acceptance.

## Complete 0.13.0 native acceptance on the Intel Mac

Keep the preceding working folder. Extract the new archive into a separate
folder, then run this block from a shell after selecting the folder that contains
`Cargo.toml` and `Makefile`. A fresh output directory avoids collisions.

```sh
(
    set -eu
    if [ -f "$HOME/.cargo/env" ]; then
        . "$HOME/.cargo/env"
    fi
    cd /path/to/extracted/Kelorin
    uname -m
    rustc --version
    make test
    make test-reference
    ./build/kelorin --version
    results=$(mktemp -d "$PWD/build/acceptance.XXXXXXXX")
    ./build/kelorin selfhost native compiler/native/main.kn -o "$results/kelorin-native"
    "$results/kelorin-native" examples/native/main.kn "$results/application.s" x86_64-macos
    cc -arch x86_64 -Wl,-no_uuid "$results/application.s" -o "$results/application"
    "$results/application"
    printf 'Acceptance outputs: %s\n' "$results"
)
```

The version line must report `Kelorin 0.13.0 — host bootstrap — bytecode 4`.
The final application prints:

```text
Kelorin — native execution
Hello, 世界
55
3628800
true
```

`make test` includes 15 native-generation checks and 40 portable native
file/argument checks on the Intel Mac. Linux hosts add six test-only fault
injections. An explicit SKIP means a suite did not validate that host. Every
comparison must pass; a failed command stops this subshell. Keep the complete
output for diagnosis and retain the previous folder until this run passes.

`make test-native` repeats only native suites. The full run also preserves source,
bytecode, reference, preview and simulated desktop regression coverage. Simulated
SDK tests do not prove visible icon badges, signing or actual preview execution.
Neither extraction nor native compiler generation changes installed associations.

## Native seed recovery

Retain the source archive, checksums and a verified native compiler. The source
bootstrap can rebuild the seed if a generated executable is lost or incompatible.
Use `selfhost native` for this explicit path; see [native self-hosting](native-selfhosting.md).
The native compiler emits assembly only, so keep a compatible system assembler,
linker and development libraries. This workflow does not install a global command
or provide automatic updates.
