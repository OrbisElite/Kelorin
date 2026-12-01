#!/bin/sh
# ==========================================================================
# KELORIN / Multi-diagnostic aggregation
#
# File     : tests/diagnostics-aggregate.sh
# Purpose  : Aggregate project check failures; import-site codes and spans.
# Contract : Two bad project units yield related diagnostics; imports locate site.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: diagnostics aggregate %s\n' "$1"; }

"$compiler" init "$work/proj" > /dev/null
printf 'fn main() { print(;\n}\n' > "$work/proj/main.kn"
printf 'fn main() { let x = ;\n}\n' > "$work/proj/tests.kn"

set +e
"$compiler" --diagnostic-format=json project check "$work/proj" > /dev/null 2>"$work/err"
status=$?
set -e
test "$status" -ne 0
grep -F '"schema":1' "$work/err" > /dev/null
grep -F 'diagnostic_aggregate' "$work/err" > /dev/null
grep -F '"related"' "$work/err" > /dev/null
# Original per-file diagnostics remain inside related[].
grep -F 'main.kn' "$work/err" > /dev/null
grep -F 'tests.kn' "$work/err" > /dev/null
passed project_aggregate_json

printf 'import "missing_module.kn" as m;\nfn main() { print(1); }\n' > "$work/imp.kn"
set +e
"$compiler" --diagnostic-format=json check "$work/imp.kn" > /dev/null 2>"$work/imp.err"
status=$?
set -e
test "$status" -ne 0
grep -F '"code":"import_resolve"' "$work/imp.err" > /dev/null
grep -F '"line":1' "$work/imp.err" > /dev/null
passed import_site_location

printf 'Diagnostics aggregate acceptance passed (%s checks).\n' "$count"
