#!/bin/sh
# ==========================================================================
# KELORIN / Native storage reuse acceptance
#
# File     : tests/native-reuse.sh
# Purpose  : Verify that released storage serves later requests of every size.
# Contract : Repeated growth finishes in a heap barely larger than one round.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native reuse %s\n' "$1"; }

case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native reuse requires an x86-64 target host.\n'; exit 0 ;;
esac

compare() {
    name=$1
    limit=$2
    cat > "$work/$name.kn"
    "$compiler" native build "$work/$name.kn" -o "$work/$name" > /dev/null
    KELORIN_MEMORY_LIMIT_MIB=$limit "$work/$name" > "$work/native.out"
    "$compiler" run "$work/$name.kn" > "$work/vm.out"
    cmp "$work/native.out" "$work/vm.out"
    passed "$name"
}

compare list_growth_reuse 2 <<'SOURCE'
fn main() {
    var i = 0;
    var total = 0;
    while (i < 20000) {
        {
            let row = [];
            var k = 0;
            while (k < 24) {
                list_append(row, k);
                k = k + 1;
            }
            total = total + length(row);
        }
        i = i + 1;
    }
    print(total);
}
SOURCE

# Large objects take whole blocks; released neighbours must join again.

compare large_object_reuse 12 <<'SOURCE'
fn main() {
    var seed = "0123456789abcdef"; var i = 0; var total = 0;
    while (i < 12) { seed = seed + seed; i = i + 1; }
    i = 0;
    while (i < 2000) {
        let size = 1 + i * 7919 % 65536;
        var piece = text_slice(seed, 0, size);
        while (length(piece) < 1000000) { piece = piece + piece; }
        total = total + length(piece);
        i = i + 1;
    }
    print(total);
}
SOURCE

compare mixed_size_reuse 8 <<'SOURCE'
fn main() {
    var seed = "0123456789abcdef"; var i = 0; var total = 0;
    while (i < 12) { seed = seed + seed; i = i + 1; }
    let recent = []; i = 0;
    while (i < 16) { list_append(recent, ""); i = i + 1; }
    i = 0;
    while (i < 60000) { list_set(recent, i % 16, text_slice(seed, 0, i * 7919 % 40000)); total = total + length(recent[i * 5 % 16]); i = i + 1; }
    print(total);
}
SOURCE

compare map_growth_reuse 8 <<'SOURCE'
fn main() {
    var i = 0; var total = 0;
    while (i < 60) {
        let values = map(); var k = 0;
        while (k < 5000) { map_set(values, to_text(k), k); k = k + 1; }
        total = total + length(values) + values["4999"];
        i = i + 1;
    }
    print(total);
}
SOURCE

printf 'Native reuse acceptance passed (%s checks).\n' "$count"
