#!/bin/sh
# © Orbis Elite, Inc.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
count=0
passed() { count=$((count + 1)); printf 'PASS: hardening corpus %s\n' "$1"; }

"$compiler" project check "$root/examples/hardening" > /dev/null
passed project_check

"$compiler" project test "$root/examples/hardening" > /dev/null
passed project_test

"$compiler" project run "$root/examples/hardening" > /dev/null
passed project_run

printf 'Hardening corpus acceptance passed (%s checks).\n' "$count"
