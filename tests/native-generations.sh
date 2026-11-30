#!/bin/sh
# ==========================================================================
# KELORIN / Native compiler reproduction
#
# File     : tests/native-generations.sh
# Purpose  : Rebuild the native compiler and verify independent execution.
# Contract : Exact generations, preserved destinations, isolated test outputs.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler="$root/build/kelorin"
case "$(uname -s):$(uname -m)" in
    Linux:x86_64) target=x86_64-linux ;;
    Darwin:x86_64) target=x86_64-macos ;;
    *) printf 'SKIP: native generations require an x86-64 target host.\n'; exit 0 ;;
esac
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native generation %s\n' "$1"; }
mkdir "$work/link"
link() {
    case "$target" in
        x86_64-linux) cc -Wl,--build-id=none "$1" -o "$work/link/program" ;;
        x86_64-macos) cc -arch x86_64 -Wl,-no_uuid "$1" -o "$work/link/program" ;;
    esac
    mv "$work/link/program" "$2"
}

# The native chain has no VM invocation after its first seed is built.

cp -R "$root/compiler" "$work/compiler"
"$compiler" selfhost native "$work/compiler/native/main.kn" -o "$work/seed" > /dev/null
passed bootstrap_seed
previous="$work/seed"
for generation in 1 2 3; do
    "$previous" "$work/compiler/native/main.kn" "$work/generation-$generation.s" "$target" --compiler > /dev/null
    link "$work/generation-$generation.s" "$work/generation-$generation"
    previous="$work/generation-$generation"
done
passed three_native_rebuilds
cmp "$work/generation-1.s" "$work/generation-2.s"
cmp "$work/generation-2.s" "$work/generation-3.s"
passed assembly_identity
cmp "$work/generation-1" "$work/generation-2"
cmp "$work/generation-2" "$work/generation-3"
passed executable_identity
"$compiler" selfhost native "$work/compiler/native/main.kn" -o "$work/recovery" > /dev/null
"$work/recovery" "$work/compiler/native/main.kn" "$work/recovery.s" "$target" --compiler > /dev/null
cmp "$work/generation-1.s" "$work/recovery.s"
passed independent_seed_recovery

# Moving the source tree verifies that the executable contains its compiler.

mv "$work/compiler" "$work/compiler-offline"
for example in main modules/main compiler/main compiler/backend; do
    "$previous" "$root/examples/native/$example.kn" "$work/application.s" "$target" > /dev/null
    link "$work/application.s" "$work/application"
    "$work/application" > "$work/native.out"
    "$compiler" run "$root/examples/native/$example.kn" > "$work/vm.out"
    cmp "$work/native.out" "$work/vm.out"
    rm "$work/application.s" "$work/application"
    passed "source_independent_$example"
done
for architecture in x86_64-linux x86_64-macos; do
    "$previous" "$root/examples/native/main.kn" "$work/$architecture.s" "$architecture" > /dev/null
    "$compiler" native emit "$root/examples/native/main.kn" "--target=$architecture" -o "$work/host-$architecture.s" > /dev/null
    cmp "$work/$architecture.s" "$work/host-$architecture.s"
    passed "${architecture}_emitter_agreement"
done
printf 'fn main( {\n' > "$work/invalid.kn"
if "$previous" "$work/invalid.kn" "$work/invalid.s" "$target" > "$work/diagnostic" 2>&1; then exit 1; fi
test ! -e "$work/invalid.s"
passed invalid_source_no_output
printf 'preserved\n' > "$work/existing.s"
if "$previous" "$root/examples/native/main.kn" "$work/existing.s" "$target" > "$work/diagnostic" 2>&1; then exit 1; fi
test "$(cat "$work/existing.s")" = preserved
passed existing_output_preserved
if "$previous" "$root/examples/native/main.kn" "$work/unsupported.s" unsupported > "$work/diagnostic" 2>&1; then exit 1; fi
test ! -e "$work/unsupported.s"
passed unsupported_target
printf 'import "b.kn" as b; fn main() {}\n' > "$work/a.kn"
printf 'import "a.kn" as a;\n' > "$work/b.kn"
if "$previous" "$work/a.kn" "$work/cycle.s" "$target" > "$work/diagnostic" 2>&1; then exit 1; fi
test ! -e "$work/cycle.s"
passed cyclic_imports
printf 'PASS: %s native generation checks\n' "$count"
