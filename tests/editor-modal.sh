#!/bin/sh
# ==========================================================================
# KELORIN / Modal terminal editor support
#
# File     : tests/editor-modal.sh
# Purpose  : Check the runtime files in each modal editor that is installed.
# Contract : Reads no user configuration. KELORIN_MODAL_EDITORS can name other
#            programs to test, separated by spaces.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT HUP INT TERM

# Compare with the formatter's own output, not with files as they happen to be.
count=0
for file in "$root"/examples/*.kn "$root"/library/*.kn "$root"/compiler/selfhost/*.kn; do
    count=$((count + 1))
    cp "$file" "$work/$count.kn"
    "$compiler" format "$work/$count.kn" >/dev/null
done
KELORIN_FILES=$(ls "$work"/*.kn)
KELORIN_MODAL="$root/integrations/modal"
KELORIN_WORK=$work
export KELORIN_FILES KELORIN_MODAL KELORIN_WORK

tested=0
for editor in ${KELORIN_MODAL_EDITORS:-vim nvim}; do
    command -v "$editor" >/dev/null 2>&1 || continue
    rm -f "$work/result"
    HOME=$work "$editor" -u NONE -i NONE -n -es -S "$root/tests/editor-modal.vim" </dev/null >"$work/log" 2>&1 || true
    # A build without scripting support cannot use these files at all.
    test -f "$work/result" || { printf 'SKIP: %s cannot run the check\n' "$(basename "$editor")"; continue; }
    if [ "$(wc -l < "$work/result")" -ne 1 ]; then
        cat "$work/result" "$work/log" >&2
        exit 1
    fi
    tested=$((tested + 1))
    printf 'PASS: modal editor files (%s)\n' "$(cat "$work/result")"
done
test "$tested" -gt 0 || printf '%s\n' 'SKIP: modal editor files (no such editor is installed)'
