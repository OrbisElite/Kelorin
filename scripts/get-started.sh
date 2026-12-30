#!/bin/sh
# ==========================================================================
# KELORIN / Get started
#
# File     : scripts/get-started.sh
# Purpose  : Build the CLI and run the first program in one offline path.
# Contract : No network; writes only under ./build and uses repo sources.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"

printf 'Building Kelorin CLI...\n'
make engine

printf '\nRunning examples/functions.kn...\n'
./build/kelorin run examples/functions.kn

printf '\nInstall editor colors (any editor that accepts VSIX packages):\n'
printf '  Extensions: Install from VSIX → Packages/Kelorin-Language.vsix\n'
printf '  Then open any .kn file and confirm language mode is Kelorin.\n'
printf '\nOptional LSP diagnostics:\n'
printf '  Settings → kelorin.executable = %s/build/kelorin\n' "$root"
printf '  Settings → kelorin.lsp.enabled = true\n'
printf '\nNext: docs/first-kn.md\n'
