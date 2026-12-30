#!/bin/sh
# ==========================================================================
# KELORIN / Language server features
#
# File     : tests/lsp-features.sh
# Purpose  : Verify editing features, positions, and damaged input over stdio.
# Contract : Offline; reads and writes only a temporary directory.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT HUP INT TERM

if ! command -v node >/dev/null 2>&1; then
    printf '%s\n' 'SKIP: language server features (node is not installed)'
    exit 0
fi
node "$root/tests/lsp-features.cjs" "$compiler" "$work"
