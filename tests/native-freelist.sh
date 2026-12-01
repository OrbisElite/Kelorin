#!/bin/sh
# ==========================================================================
# KELORIN / Native freelist acceptance
#
# File     : tests/native-freelist.sh
# Purpose  : Verify freelist symbols + watermark reclaim under ordinary budget.
# Contract : Lkn_free/Lkn_freelist reserved; bump path + watermark stay green.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native freelist %s\n' "$1"; }

case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native freelist requires an x86-64 target host.\n'; exit 0 ;;
esac

compare() {
    name=$1
    cat > "$work/$name.kn"
    "$compiler" native build "$work/$name.kn" -o "$work/$name" > /dev/null
    "$work/$name" > "$work/native.out"
    "$compiler" run "$work/$name.kn" > "$work/vm.out"
    cmp "$work/native.out" "$work/vm.out"
    passed "$name"
}

compare list_growth_reuse <<'SOURCE'
fn main() {
    var i = 0;
    var total = 0;
    while (i < 500) {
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

"$compiler" native emit "$work/list_growth_reuse.kn" -o "$work/list_growth_reuse.s" > /dev/null
grep -F 'Lkn_free:' "$work/list_growth_reuse.s" > /dev/null
grep -F 'Lkn_freelist' "$work/list_growth_reuse.s" > /dev/null
passed freelist_symbols_emitted

grep -F 'Lkn_reclaim_' "$work/list_growth_reuse.s" > /dev/null
passed watermark_still_present

printf 'Native freelist acceptance passed (%s checks).\n' "$count"
