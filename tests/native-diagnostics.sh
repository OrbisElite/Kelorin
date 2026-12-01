#!/bin/sh
# ==========================================================================
# KELORIN / Native source-site diagnostics
#
# File     : tests/native-diagnostics.sh
# Purpose  : Verify native runtime failures include codes and module sites.
# Contract : Successful programs stay silent on stderr; failures cite sites.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native diagnostics %s\n' "$1"; }

case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native diagnostics require an x86-64 target host.\n'; exit 0 ;;
esac

reject_site() {
    name=$1
    expected_message=$2
    expected_site=$3
    cat > "$work/$name.kn"
    "$compiler" native build "$work/$name.kn" -o "$work/$name" > /dev/null
    set +e
    "$work/$name" > "$work/$name.out" 2> "$work/$name.err"
    status=$?
    set -e
    test "$status" -eq 1
    grep -F "$expected_message" "$work/$name.err" > /dev/null || { cat "$work/$name.err" >&2; exit 1; }
    grep -F "$expected_site" "$work/$name.err" > /dev/null || { cat "$work/$name.err" >&2; exit 1; }
    passed "$name"
}

reject_site assert_site 'Kelorin native: assertion: assertion failed' 'at module 0, line 2, column 5' <<'SOURCE'
fn main() {
    assert(false);
}
SOURCE

reject_site overflow_site 'Kelorin native: overflow: integer overflow' 'at module 0, line 2, column 5' <<'SOURCE'
fn main() {
    print(9223372036854775807 + 1);
}
SOURCE

reject_site division_site 'Kelorin native: division: division by zero' 'at module 0, line 2, column 5' <<'SOURCE'
fn main() {
    print(1 / 0);
}
SOURCE

reject_site while_site 'Kelorin native: assertion: assertion failed' 'at module 0, line 4, column 9' <<'SOURCE'
fn main() {
    var i = 0;
    while (i < 1) {
        assert(false);
        i = i + 1;
    }
}
SOURCE

# Callee failure must cite the callee statement, not the caller's restored site.
reject_site callee_site 'Kelorin native: assertion: assertion failed' 'at module 0, line 2, column 5' <<'SOURCE'
fn boom() {
    assert(false);
}
fn main() {
    boom();
}
SOURCE

# After a successful call, the caller site must be restored for later failures.
reject_site restore_site 'Kelorin native: assertion: assertion failed' 'at module 0, line 6, column 5' <<'SOURCE'
fn ok() {
    return;
}
fn main() {
    ok();
    assert(false);
}
SOURCE

reject_site type_site 'Kelorin native: type: value has an incompatible type' 'at module 0, line 2, column 5' <<'SOURCE'
fn boom(x) {
    return length(x);
}
fn main() {
    boom(1);
}
SOURCE

reject_site bounds_site 'Kelorin native: bounds: index out of range' 'at module 0, line 2, column 5' <<'SOURCE'
fn main() {
    print([1, 2][2]);
}
SOURCE

printf 'fn main() { print(1 + 2); }\n' > "$work/ok.kn"
"$compiler" native build "$work/ok.kn" -o "$work/ok" > /dev/null
"$work/ok" > "$work/ok.out" 2> "$work/ok.err"
test ! -s "$work/ok.err"
grep -F '3' "$work/ok.out" > /dev/null
passed 'clean success stderr'

printf 'Native diagnostics acceptance passed (%s checks).\n' "$count"
