#!/bin/sh
# ==========================================================================
# KELORIN / Native arena reclaim acceptance
#
# File     : tests/native-memory.sh
# Purpose  : Verify non-escaping while bodies release arena watermarks safely.
# Contract : Escaping bodies keep prior exhaustion behavior; output matches VM.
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

compare() {
    name=$1
    cat > "$work/$name.kn"
    "$compiler" native build "$work/$name.kn" -o "$work/$name" > /dev/null
    "$work/$name" > "$work/native.out"
    "$compiler" run "$work/$name.kn" > "$work/vm.out"
    cmp "$work/native.out" "$work/vm.out"
    passed "$name"
}

# Local temporary text inside the loop must reclaim and finish under the arena.
compare reclaim_text_slice <<'SOURCE'
fn main() {
    let base = "abcdefghijklmnopqrstuvwxyz";
    var i = 0;
    var total = 0;
    while (i < 3000) {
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
    while (i < 500) {
        let row = [];
        list_append(row, i);
        list_append(row, i + 1);
        total = total + length(row) + row[0];
        i = i + 1;
    }
    print(total);
}
SOURCE

# Escaping assignment into an outer text binding must still exhaust the arena.
cat > "$work/escape_assign.kn" <<'SOURCE'
fn main() {
    var s = "x"; var i = 0;
    while (i < 15) { s = s + s; i = i + 1; }
    i = 0;
    while (i < 3000) { s = text_slice(s, 0, length(s)); i = i + 1; }
}
SOURCE
"$compiler" native build "$work/escape_assign.kn" -o "$work/escape_assign" > /dev/null
if "$work/escape_assign" > "$work/out" 2> "$work/err"; then exit 1; fi
grep -F 'native arena capacity exceeded' "$work/err" > /dev/null
passed escape_assign_still_exhausts

# Append into an outer list must not reclaim (alias escapes).
cat > "$work/escape_append.kn" <<'SOURCE'
fn main() {
    let outer = [];
    var i = 0;
    while (i < 10) {
        list_append(outer, i);
        i = i + 1;
    }
    print(length(outer));
}
SOURCE
"$compiler" native emit "$work/escape_append.kn" -o "$work/escape_append.s" > /dev/null
if grep -F 'Lkn_reclaim_' "$work/escape_append.s" > /dev/null; then
    printf 'escaping append unexpectedly reclaimed\n' >&2
    exit 1
fi
"$compiler" native build "$work/escape_append.kn" -o "$work/escape_append" > /dev/null
"$work/escape_append" > "$work/native.out"
"$compiler" run "$work/escape_append.kn" > "$work/vm.out"
cmp "$work/native.out" "$work/vm.out"
passed escape_append_no_reclaim

# User calls disable reclaim.
cat > "$work/escape_call.kn" <<'SOURCE'
fn touch(n) { return n; }
fn main() {
    var i = 0;
    while (i < 10) {
        let piece = text_slice("abcdef", 0, 3);
        i = touch(i) + 1;
        print(length(piece));
    }
}
SOURCE
"$compiler" native emit "$work/escape_call.kn" -o "$work/escape_call.s" > /dev/null
if grep -F 'Lkn_reclaim_' "$work/escape_call.s" > /dev/null; then
    printf 'user call body unexpectedly reclaimed\n' >&2
    exit 1
fi
"$compiler" native build "$work/escape_call.kn" -o "$work/escape_call" > /dev/null
"$work/escape_call" > "$work/native.out"
"$compiler" run "$work/escape_call.kn" > "$work/vm.out"
cmp "$work/native.out" "$work/vm.out"
passed escape_call_no_reclaim

# Eligible body must emit reclaim markers.
"$compiler" native emit "$work/reclaim_text_slice.kn" -o "$work/reclaim_text_slice.s" > /dev/null
grep -F 'Lkn_reclaim_' "$work/reclaim_text_slice.s" > /dev/null
passed reclaim_marker_emitted

# Poison released arena bytes after the reclaim label; behavior must match VM.
python3 - "$work/reclaim_text_slice.s" "$work/poison.s" <<'PY'
import sys
src, dst = sys.argv[1], sys.argv[2]
text = open(src).read().splitlines(True)
out = []
poison = """\
    movq Lkn_arena_used(%rip), %rcx
    leaq Lkn_arena(%rip), %rdx
    movq %rax, %r8
    addq %rdx, %r8
    addq %rdx, %rcx
Lkn_poison_loop:
    cmpq %rcx, %r8
    jae Lkn_poison_done
    movb $0xA5, (%r8)
    incq %r8
    jmp Lkn_poison_loop
Lkn_poison_done:
"""
for line in text:
    out.append(line)
    if line.startswith("Lkn_reclaim_"):
        out.append(poison)
open(dst, "w").writelines(out)
PY
cc -o "$work/poison" "$work/poison.s" 2>/dev/null || clang -o "$work/poison" "$work/poison.s"
"$work/poison" > "$work/poison.out"
"$compiler" run "$work/reclaim_text_slice.kn" > "$work/vm.out"
cmp "$work/poison.out" "$work/vm.out"
passed reclaim_poison_matches_vm

printf 'Native memory acceptance passed (%s checks).\n' "$count"
