#!/bin/sh
# ==========================================================================
# KELORIN / Projects
#
# File     : tests/projects.sh
# Purpose  : Verify initialization, descriptor validation, execution, and
#            collision safety.
# Scope    : Independent, general-purpose Kelorin development.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
project="$work/example project"
"$compiler" init "$project" > "$work/init"
"$compiler" project check "$project"
"$compiler" project run "$project" > "$work/run"
grep -Fx 'Hello, Kelorin!' "$work/run" > /dev/null
"$compiler" project test "$project" > "$work/test"
grep -Fx 'Project tests passed' "$work/test" > /dev/null
"$compiler" project build "$project" -o program.kbc
"$compiler" execute "$project/program.kbc" > "$work/execute"
cmp "$work/run" "$work/execute"
cp "$project/program.kbc" "$work/saved.kbc"
if "$compiler" project build "$project" -o program.kbc 2> "$work/error"; then exit 1; fi
cmp "$work/saved.kbc" "$project/program.kbc"
cp "$project/main.kn" "$work/saved.kn"
if "$compiler" init "$project" 2> "$work/error"; then exit 1; fi
cmp "$work/saved.kn" "$project/main.kn"
ln -s "$project" "$work/linked"
if "$compiler" init "$work/linked" 2> "$work/error"; then exit 1; fi
cmp "$work/saved.kn" "$project/main.kn"
count=8
reject() {
 count=$((count+1))
 printf '%b\n' "$2" > "$project/kelorin.project"
 if "$compiler" project check "$project" > "$work/out" 2> "$work/error"; then
   printf 'Unexpected project success: %s\n' "$1" >&2; exit 1
 fi
 grep -F "$3" "$work/error" > /dev/null
}
reject unknown 'format=1\nentry=main.kn\ntest=tests.kn\nextra=yes' 'unknown project field'
reject version 'format=2\nentry=main.kn\ntest=tests.kn' 'unsupported project format'
reject duplicate 'format=1\nentry=main.kn\nentry=main.kn\ntest=tests.kn' 'duplicate project field'
reject duplicate_version 'format=1\nformat=1\nentry=main.kn\ntest=tests.kn' 'duplicate project format'
reject missing 'format=1\nentry=main.kn' 'requires format, entry, and test'
reject syntax 'format:1\nentry=main.kn\ntest=tests.kn' 'expected key = value'
reject traversal 'format=1\nentry=../main.kn\ntest=tests.kn' 'without dot segments'
reject absolute 'format=1\nentry=/main.kn\ntest=tests.kn' 'without dot segments'
reject extension 'format=1\nentry=main.txt\ntest=tests.kn' 'relative .kn'
reject missing_source 'format=1\nentry=missing.kn\ntest=tests.kn' 'cannot open source'
printf 'format=1\r\nentry=main.kn\r\ntest=tests.kn\r\n' > "$project/kelorin.project"
"$compiler" project check "$project"
count=$((count+1))
printf 'fn main(){assert(false);}\n' > "$project/tests.kn"
if "$compiler" project test "$project" 2> "$work/error"; then exit 1; fi
grep -F 'assertion failed' "$work/error" > /dev/null
count=$((count+1))
# check must parse the test entry without executing either program.
printf 'fn main(){print("must not run");}\n' > "$project/main.kn"
"$compiler" project check "$project" > "$work/check"
test ! -s "$work/check"
printf 'fn bad( {}\n' > "$project/tests.kn"
if "$compiler" project check "$project" 2> "$work/error"; then exit 1; fi
count=$((count+1))
"$compiler" project run "$root/examples/project" > "$work/application"
printf 'Kelorin local project\n3\n' > "$work/expected"
cmp "$work/application" "$work/expected"
"$compiler" project test "$root/examples/project" > "$work/project-test"
grep -Fx 'Project tests passed' "$work/project-test" > /dev/null
count=$((count+1))
printf 'PASS: %s project scenarios; offline initialization, check/run/test/build, descriptor errors, and collision preservation\n' "$count"
