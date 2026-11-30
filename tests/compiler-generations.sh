#!/bin/sh
# ==========================================================================
# KELORIN / Compiler generation acceptance
#
# File     : tests/compiler-generations.sh
# Purpose  : Verify reproduction, saved compiler use, and preserved outputs.
# Contract : All generated files remain in an isolated temporary directory.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler="$root/build/kelorin"
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0

passed() { count=$((count + 1)); printf 'PASS: generation %s\n' "$1"; }
rejected() {
    expected=$1
    shift
    if "$@" > "$work/stdout" 2> "$work/stderr"; then
        printf 'Unexpected success: %s\n' "$*" >&2
        exit 1
    fi
    if ! grep -F "$expected" "$work/stderr" > /dev/null; then
        cat "$work/stderr" >&2
        exit 1
    fi
    passed "$expected"
}

mkdir "$work/sources"
cp "$root"/compiler/selfhost/*.kn "$work/sources/"
"$compiler" selfhost build "$work/sources" -o "$work/compiler.kbc" > "$work/generation.log"
grep -F 'Generation 2 matches generation 1 byte-for-byte.' "$work/generation.log" > /dev/null
grep -F 'Generation 3 matches generation 2 byte-for-byte.' "$work/generation.log" > /dev/null
passed three_generations

# The saved compiler, rather than the embedded seed, builds another verified copy.

"$compiler" "--compiler-bytecode=$work/compiler.kbc" selfhost build "$work/sources" -o "$work/rebuilt.kbc" > "$work/rebuild.log"
cmp "$work/compiler.kbc" "$work/rebuilt.kbc"
passed saved_compiler_rebuild

# Remove the compiler sources from their original location before compiling apps.

mv "$work/sources" "$work/sources-moved"
"$compiler" "--compiler-bytecode=$work/compiler.kbc" run "$root/examples/compiler/main.kn" > "$work/actual"
"$compiler" run "$root/examples/compiler/main.kn" > "$work/expected"
cmp "$work/actual" "$work/expected"
passed source_free_compiler_use
"$compiler" "--compiler-bytecode=$work/compiler.kbc" compile "$root/examples/compiler/main.kn" -o "$work/application.kbc"
"$compiler" execute "$work/application.kbc" > "$work/actual"
cmp "$work/actual" "$work/expected"
passed application_bytecode
"$compiler" "--compiler-bytecode=$work/compiler.kbc" project test "$root/examples/project" > "$work/project.log"
grep -F 'Project tests passed' "$work/project.log" > /dev/null
passed project_workflow

cp "$work/compiler.kbc" "$work/preserved.kbc"
rejected 'output already exists' "$compiler" selfhost build "$work/sources-moved" -o "$work/compiler.kbc"
cmp "$work/compiler.kbc" "$work/preserved.kbc"
passed existing_output_preserved
ln -s "$work/preserved.kbc" "$work/alias.kbc"
rejected 'output already exists' "$compiler" selfhost build "$work/sources-moved" -o "$work/alias.kbc"
cmp "$work/compiler.kbc" "$work/preserved.kbc"
passed symlink_target_preserved
printf 'broken' > "$work/invalid.kbc"
rejected 'unsupported bytecode' "$compiler" "--compiler-bytecode=$work/invalid.kbc" check "$root/examples/compiler/main.kn"
rejected 'unsupported bytecode' "$compiler" "--compiler-bytecode=$work/invalid.kbc" selfhost verify "$work/sources-moved"
rejected 'regular file' "$compiler" "--compiler-bytecode=$work/sources-moved" check "$root/examples/compiler/main.kn"
rejected 'cannot resolve compiler bytecode' "$compiler" "--compiler-bytecode=$work/absent.kbc" check "$root/examples/compiler/main.kn"

# A bytecode program without compiler entry points cannot silently use the seed.

printf 'fn main() { print("ordinary program"); }\n' > "$work/ordinary.kn"
"$compiler" compile "$work/ordinary.kn" -o "$work/ordinary.kbc"
rejected 'entry function is missing' "$compiler" "--compiler-bytecode=$work/ordinary.kbc" check "$root/examples/compiler/main.kn"
printf 'fn main( {\n' > "$work/invalid.kn"
rejected 'expected_token' "$compiler" "--compiler-bytecode=$work/compiler.kbc" compile "$work/invalid.kn" -o "$work/absent-output.kbc"
test ! -e "$work/absent-output.kbc"
passed invalid_source_creates_no_output

# Saved compiler paths remain valid after project commands change directory.

(cd "$work" && "$compiler" --compiler-bytecode=compiler.kbc project test "$root/examples/project") > "$work/relative.log"
grep -F 'Project tests passed' "$work/relative.log" > /dev/null
passed relative_compiler_path
# Saved native emission must work after the compiler source directory moves.

for target in x86_64-linux x86_64-macos; do
    "$compiler" "--compiler-bytecode=$work/compiler.kbc" native emit "$root/examples/native/main.kn" "--target=$target" -o "$work/saved-$target.s" > /dev/null
    "$compiler" native emit "$root/examples/native/main.kn" "--target=$target" -o "$work/seed-$target.s" > /dev/null
    cmp "$work/saved-$target.s" "$work/seed-$target.s"
    passed "saved_native_$target"
done
rejected 'entry function is missing' "$compiler" "--compiler-bytecode=$work/ordinary.kbc" native emit "$root/examples/native/main.kn" --target=x86_64-linux -o "$work/not-native.s"
test ! -e "$work/not-native.s"

# Data/module emission must also survive the source-free compiler boundary.

for target in x86_64-linux x86_64-macos; do
    "$compiler" "--compiler-bytecode=$work/compiler.kbc" native emit "$root/examples/native/modules/main.kn" "--target=$target" -o "$work/data-$target.s" > /dev/null
    "$compiler" native emit "$root/examples/native/modules/main.kn" "--target=$target" -o "$work/data-seed-$target.s" > /dev/null
    cmp "$work/data-$target.s" "$work/data-seed-$target.s"
    passed "saved_native_data_$target"
done
case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64)
        "$compiler" "--compiler-bytecode=$work/compiler.kbc" native build "$root/examples/native/modules/main.kn" -o "$work/saved-native-data" > /dev/null
        "$work/saved-native-data" > "$work/data-native.out"
        "$compiler" run "$root/examples/native/modules/main.kn" > "$work/data-vm.out"
        cmp "$work/data-native.out" "$work/data-vm.out"
        passed saved_native_data_execution
        ;;
    *) printf 'SKIP: saved native data execution requires an x86-64 target host.\n' ;;
esac

printf 'PASS: %s compiler generation checks\n' "$count"
