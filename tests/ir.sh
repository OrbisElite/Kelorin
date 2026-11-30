#!/bin/sh
# ==========================================================================
# KELORIN / IR component acceptance
#
# File     : tests/ir.sh
# Purpose  : Run isolated lowering and verifier suites from source and bytecode.
# Contract : Preserve normal VM budgets and compare both execution paths.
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

for entry in expressions functions control_flow short_circuit imports values \
    schema_errors operand_errors stack_errors join_errors scope_errors function_errors \
    export_errors locations serialization syntax_failure instruction_limit body_limit \
    stack_limit scope_limit instruction_capacity long_expression unreachable_shape \
    cyclic_graph malformed_records serialization_limit; do
    count=$((count+1))
    printf 'import "ir_tests.kn" as tests; fn main() { tests.%s(); print("IR workload passed."); }\n' "$entry" > "$work/case.kn"
    "$compiler" run "$work/case.kn" > "$work/source"
    "$compiler" compile "$work/case.kn" -o "$work/ir-$count.kbc"
    "$compiler" execute "$work/ir-$count.kbc" > "$work/bytecode"
    cmp "$work/source" "$work/bytecode"
    printf 'PASS: %s\n' "$entry"
done

printf 'PASS: %s IR workloads; lowering, graph verification, malformed input, bounds, and source/bytecode parity\n' "$count"
