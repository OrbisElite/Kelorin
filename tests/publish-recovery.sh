#!/bin/sh
# ==========================================================================
# KELORIN / Atomic publish crash/recovery matrix
#
# File     : tests/publish-recovery.sh
# Purpose  : Verify bytecode publish refuses clobber and cleans staging.
# Contract : Existing outputs preserved; failed publishes leave no corrupt .kbc.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: publish recovery %s\n' "$1"; }

printf 'fn main() { print(1); }\n' > "$work/ok.kn"
"$compiler" compile "$work/ok.kn" -o "$work/ok.kbc" > /dev/null
test -f "$work/ok.kbc"
passed first_publish

printf 'preserved\n' > "$work/existing.kbc"
if "$compiler" compile "$work/ok.kn" -o "$work/existing.kbc" > /dev/null 2>"$work/err"; then
  exit 1
fi
test "$(cat "$work/existing.kbc")" = "preserved"
grep -E 'already exists|cannot' "$work/err" > /dev/null
passed refuse_existing

# Staging temps must not survive a successful publish.
leftovers=$(find "$work" -name '.kelorin-bytecode-*.tmp' 2>/dev/null | wc -l | tr -d ' ')
test "$leftovers" = "0"
passed no_staging_leftovers

# Native assembly publication also refuses existing destinations.
"$compiler" native emit "$work/ok.kn" -o "$work/ok.s" > /dev/null
printf 'keep\n' > "$work/keep.s"
if "$compiler" native emit "$work/ok.kn" -o "$work/keep.s" > /dev/null 2>"$work/err"; then
  exit 1
fi
test "$(cat "$work/keep.s")" = "keep"
passed native_refuse_existing

printf 'Publish recovery acceptance passed (%s checks).\n' "$count"
