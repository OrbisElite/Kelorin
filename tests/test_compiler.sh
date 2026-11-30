#!/bin/sh
# ==========================================================================
# KELORIN / Test Compiler
#
# File     : tests/test_compiler.sh
# Purpose  : Verify test compiler contracts and regression behavior.
# Scope    : Independent, general-purpose Kelorin development.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler="$root/build/kelorinc"
temporary=$(mktemp -d)
trap 'rm -rf "$temporary"' EXIT HUP INT TERM

"$compiler" compile "$root/examples/compiler.kn" -o "$temporary/hello.kbc"
actual=$("$compiler" execute "$temporary/hello.kbc")
test "$actual" = "Hello, Kelorin!"

cat > "$temporary/arithmetic.kn" <<'SOURCE'
let base = 40;
let answer = base + 2 * 3;
print(answer);
SOURCE
"$compiler" compile "$temporary/arithmetic.kn" -o "$temporary/arithmetic.kbc"
actual=$("$compiler" execute "$temporary/arithmetic.kbc")
test "$actual" = "46"

cat > "$temporary/boolean.kn" <<'SOURCE'
let passed = 3 < 5;
print(passed);
SOURCE
"$compiler" compile "$temporary/boolean.kn" -o "$temporary/boolean.kbc"
actual=$("$compiler" execute "$temporary/boolean.kbc")
test "$actual" = "true"

cat > "$temporary/division.kn" <<'SOURCE'
print(4 / 0);
SOURCE
"$compiler" compile "$temporary/division.kn" -o "$temporary/division.kbc"
if "$compiler" execute "$temporary/division.kbc" > /dev/null 2>&1; then
    echo "division by zero unexpectedly succeeded" >&2
    exit 1
fi

cat > "$temporary/overflow.kn" <<'SOURCE'
print(9223372036854775807 + 1);
SOURCE
"$compiler" compile "$temporary/overflow.kn" -o "$temporary/overflow.kbc"
if "$compiler" execute "$temporary/overflow.kbc" > /dev/null 2>&1; then
    echo "integer overflow unexpectedly succeeded" >&2
    exit 1
fi
echo "compiler tests passed"
