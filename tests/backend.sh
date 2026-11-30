#!/bin/sh
# ==========================================================================
# KELORIN / Backend acceptance
#
# File     : tests/backend.sh
# Purpose  : Verify graph and bytecode contracts through source and bytecode.
# Contract : Isolated fixtures and ordinary runtime resource budgets.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
cp "$root"/compiler/selfhost/*.kn "$work/"
count=0

for entry in single deterministic shared_import nested_functions shapes identities \
    edges cycles unreachable mutation output_limit graph_limit instruction_capacity; do
    count=$((count+1))
    printf 'import "backend_tests.kn" as tests; fn main() { tests.%s(); print("Backend workload passed."); }\n' "$entry" > "$work/case.kn"
    "$compiler" run "$work/case.kn" > "$work/source"
    "$compiler" compile "$work/case.kn" -o "$work/backend-$count.kbc"
    "$compiler" execute "$work/backend-$count.kbc" > "$work/bytecode"
    cmp "$work/source" "$work/bytecode"
    printf 'PASS: backend %s\n' "$entry"
done

printf 'PASS: %s backend workloads; graph validation, relocation, bytecode, mutation, and limits\n' "$count"
