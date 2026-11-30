#!/bin/sh
# ==========================================================================
# KELORIN / Semantic component acceptance
#
# File     : tests/semantics.sh
# Purpose  : Verify semantic models from source and serialized bytecode.
# Contract : Isolated workloads retain the normal execution and memory budgets.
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

for entry in local_bindings initialization parameter_scope late_capture recursion \
    conditional_bindings repeated_bindings builtin_shadowing capture_write expressions \
    source_locations invalid_source module_interface module_shadowing invalid_interface \
    finding_limit resolution_limit resolution_capacity long_expression deterministic; do
    count=$((count+1))
    printf 'import "semantic_tests.kn" as tests; fn main() { tests.%s(); }\n' "$entry" > "$work/case.kn"
    "$compiler" run "$work/case.kn" > "$work/source"
    "$compiler" compile "$work/case.kn" -o "$work/semantic-$count.kbc"
    "$compiler" execute "$work/semantic-$count.kbc" > "$work/bytecode"
    cmp "$work/source" "$work/bytecode"
    printf 'PASS: %s\n' "$entry"
done

printf 'PASS: %s semantic workloads; scopes, resolution, captures, interfaces, bounds, and source/bytecode parity\n' "$count"
