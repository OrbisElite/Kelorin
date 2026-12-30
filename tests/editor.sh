#!/bin/sh
# ==========================================================================
# KELORIN / Editor files
#
# File     : tests/editor.sh
# Purpose  : Run every editor test that needs a script engine.
# Contract : Skips with a message when node is not installed. Needs no
#            network and no packages.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
if ! command -v node >/dev/null 2>&1; then
    printf '%s\n' 'SKIP: editor package, highlighting, and client (node is not installed)'
    exit 0
fi
node "$root/tests/editor.cjs"
node "$root/tests/editor-scopes.cjs"
node "$root/tests/editor-client.cjs"
