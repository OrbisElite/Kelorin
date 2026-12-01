#!/bin/sh
# © Orbis Elite, Inc.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
mkdir -p "$root/build"

version=$("$compiler" --version)
identity=$("$compiler" identity)
json=$("$compiler" identity --json)

printf '%s\n' "$version" | grep -F 'Kelorin 0.13.0' >/dev/null
test "$version" = "$identity"
printf '%s\n' "$json" | grep -F '"compiler":"0.13.0"' >/dev/null
printf '%s\n' "$json" | grep -F '"bytecode_format":4' >/dev/null
printf '%s\n' "$json" | grep -F '"native_profile":3' >/dev/null
printf '%s\n' "$json" | grep -F '"project_format":1' >/dev/null

broken=$(mktemp)
trap 'rm -f "$broken"' EXIT
printf 'fn main() { print(;\n}\n' > "$broken"
set +e
"$compiler" --diagnostic-format=json check "$broken" >/dev/null 2>"$root/build/.identity-json.err"
status=$?
set -e
test "$status" -ne 0
grep -F '"schema":1' "$root/build/.identity-json.err" >/dev/null
grep -F '"severity":"error"' "$root/build/.identity-json.err" >/dev/null
printf 'PASS: identity and diagnostic JSON\n'
