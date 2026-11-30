#!/bin/sh
# © Orbis Elite, Inc.
set -eu
directory=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
. "$directory/common.sh"
printf '%s\n' 'KELORIN · Development environment check' '© Orbis Elite, Inc.'
kn_require_host
printf 'Host architecture: %s\n' "$(uname -m)"
if command -v sw_vers >/dev/null 2>&1; then printf 'System version: %s\n' "$(sw_vers -productVersion)"; fi
kn_require_tools
printf 'SDK: %s\n' "$kn_sdk"
printf '%s\n' 'PASS: native compiler, SDK, build, signing, and bundle tools are available.'
printf '%s\n' 'This check does not install software, select a signing identity, or verify desktop preview activation.'
