#!/bin/sh
# ==========================================================================
# KELORIN / Native memory acceptance
#
# File     : tests/native-memory.sh
# Purpose  : Verify that temporary storage is reclaimed wherever it is created.
# Contract : Loops finish within a small limit; output matches the VM.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native memory %s\n' "$1"; }

case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native memory requires an x86-64 target host.\n'; exit 0 ;;
esac

# Four mebibytes hold the live values of each program, but not its garbage.

compare() {
    name=$1
    cat > "$work/$name.kn"
    "$compiler" native build "$work/$name.kn" -o "$work/$name" > /dev/null
    KELORIN_MEMORY_LIMIT_MIB=4 "$work/$name" > "$work/native.out"
    "$compiler" run "$work/$name.kn" > "$work/vm.out"
    cmp "$work/native.out" "$work/vm.out"
    passed "$name"
}

compare reclaim_text_slice <<'SOURCE'
fn main() {
    let base = "abcdefghijklmnopqrstuvwxyz";
    var i = 0;
    var total = 0;
    while (i < 300000) {
        let piece = text_slice(base, 0, length(base));
        total = total + length(piece);
        i = i + 1;
    }
    print(total);
}
SOURCE

compare reclaim_local_list <<'SOURCE'
fn main() {
    var i = 0;
    var total = 0;
    while (i < 50000) {
        let row = [];
        list_append(row, i);
        list_append(row, i + 1);
        total = total + length(row) + row[0];
        i = i + 1;
    }
    print(total);
}
SOURCE

# Values that replace one another in an outer binding are reclaimed as well.

compare reclaim_replaced_binding <<'SOURCE'
fn main() {
    var s = "x"; var i = 0;
    while (i < 15) { s = s + s; i = i + 1; }
    i = 0;
    while (i < 3000) { s = text_slice(s, 0, length(s)); i = i + 1; }
    print(length(s));
}
SOURCE

compare keep_outer_list <<'SOURCE'
fn main() {
    let outer = [];
    var i = 0;
    while (i < 200000) {
        let text = "row " + to_text(i);
        if (i % 1000 == 0) { list_append(outer, text); }
        i = i + 1;
    }
    print(length(outer)); print(outer[0] + outer[199]);
}
SOURCE

compare reclaim_across_calls <<'SOURCE'
fn touch(n) { let text = "call " + to_text(n); return length(text) - length(text) + n; }
fn main() {
    var i = 0;
    var total = 0;
    while (i < 200000) {
        let piece = text_slice("abcdef", 0, 3);
        i = touch(i) + 1;
        total = total + length(piece);
    }
    print(total);
}
SOURCE

compare reclaim_module_values <<'SOURCE'
var current = [];
fn main() {
    var i = 0;
    while (i < 100000) { current = [i, current == current]; i = i + 1; }
    print(current[0]);
}
SOURCE

printf 'Native memory acceptance passed (%s checks).\n' "$count"
