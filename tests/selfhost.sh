#!/bin/sh
# ==========================================================================
# KELORIN / Self-hosting component acceptance
# File     : tests/selfhost.sh
# Purpose  : Exercise .kn syntax components from source and saved bytecode.
# Isolation: Each workload uses a fresh VM with the unchanged execution budget.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
"$compiler" project check "$root/compiler/selfhost"
count=0
check() {
    count=$((count+1))
    source=$1
    "$compiler" run "$source" > "$work/source-$count"
    "$compiler" compile "$source" -o "$work/syntax-$count.kbc"
    "$compiler" execute "$work/syntax-$count.kbc" > "$work/bytecode-$count"
    cmp "$work/source-$count" "$work/bytecode-$count"
}
for suite in tests lexer_tests parser_tests parser_errors parser_limits parser_capacity; do
    check "$root/compiler/selfhost/$suite.kn"
done
cp "$root"/compiler/selfhost/*.kn "$work/"
for entry in list_accepted list_rejected parameters_accepted parameters_rejected; do
    printf 'import "parser_sequences.kn" as tests; fn main() { tests.%s(); }\n' "$entry" > "$work/sequence.kn"
    check "$work/sequence.kn"
done
printf 'PASS: %s self-hosting workloads; lexer, retained syntax, diagnostics, recovery, bounds, and source/bytecode parity\n' "$count"
