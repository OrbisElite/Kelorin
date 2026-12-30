#!/bin/sh
# ==========================================================================
# KELORIN / Native lifetime acceptance
#
# File     : tests/native-lifetime.sh
# Purpose  : Verify how long values live around blocks, loops, and calls.
# Contract : Values outlive the scope that made them exactly while reachable.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native lifetime %s\n' "$1"; }

case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native lifetime requires an x86-64 target host.\n'; exit 0 ;;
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

compare nested_block_temps <<'SOURCE'
fn main() {
    var i = 0;
    var total = 0;
    while (i < 2000) {
        {
            let piece = text_slice("abcdefghijklmnopqrstuvwxyz", 0, 10);
            total = total + length(piece);
        }
        i = i + 1;
    }
    print(total);
}
SOURCE

compare if_branch_temps <<'SOURCE'
fn main() {
    var i = 0;
    var total = 0;
    while (i < 1500) {
        if (i % 2 == 0) {
            let a = text_slice("hello-world-kelorin", 0, 5);
            total = total + length(a);
        } else {
            let b = [];
            list_append(b, i);
            total = total + length(b);
        }
        i = i + 1;
    }
    print(total);
}
SOURCE

compare many_local_lists <<'SOURCE'
fn main() {
    var n = 0;
    var sum = 0;
    while (n < 800) {
        let row = [];
        list_append(row, n);
        list_append(row, n + 1);
        list_append(row, n + 2);
        sum = sum + length(row) + row[1];
        n = n + 1;
    }
    print(sum);
}
SOURCE

# Values that leave their scope must survive a collection at every allocation.

cat > "$work/escaping.kn" <<'SOURCE'
let registry = map();
fn build(n) { let local = ["built" + to_text(n)]; return local; }
fn store(n) { let local = "stored" + to_text(n); map_set(registry, "entry" + to_text(n), local); }
fn main() {
    var outer = []; var last = "";
    for (var i = 0; i < 20; i = i + 1) {
        { let inner = build(i); if (i % 2 == 0) { list_append(outer, inner); } else { outer = [outer, inner]; } }
        { let text = "last" + to_text(i); last = text; if (i == 15) { break; } }
        store(i);
    }
    print(last); print(outer[1][0]); print(outer[0][2 - 1][0]); print(length(registry)); print(registry["entry3"]);
}
SOURCE
"$root/tests/native-stress.sh" native build "$work/escaping.kn" -o "$work/escaping"
"$work/escaping" > "$work/native.out"
"$compiler" run "$work/escaping.kn" > "$work/vm.out"
cmp "$work/native.out" "$work/vm.out"
passed escaping_values_survive

# Growth that stays reachable still ends at a limit.

cat > "$work/escape_grow.kn" <<'SOURCE'
fn main() {
    var s = "x";
    while (true) { s = s + s; }
}
SOURCE
"$compiler" native build "$work/escape_grow.kn" -o "$work/escape_grow" > /dev/null
if "$work/escape_grow" > "$work/out" 2> "$work/err"; then exit 1; fi
grep -F 'string length limit exceeded' "$work/err" > /dev/null
passed escaping_growth_still_stops

printf 'Native lifetime acceptance passed (%s checks).\n' "$count"
