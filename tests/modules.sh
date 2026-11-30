#!/bin/sh
# ==========================================================================
# KELORIN / Modules
#
# File     : tests/modules.sh
# Purpose  : Verify module isolation, initialization, diagnostics, and
#            portable bytecode.
# Scope    : Independent, general-purpose Kelorin development.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
mkdir "$work/source files"
source_dir="$work/source files"
count=0
accept() {
    count=$((count + 1))
    printf '%s\n' "$2" > "$source_dir/main.kn"
    printf '%b\n' "$3" > "$work/expected"
    "$compiler" check "$source_dir/main.kn"
    "$compiler" run "$source_dir/main.kn" > "$work/actual"
    diff -u "$work/expected" "$work/actual"
    "$compiler" compile "$source_dir/main.kn" -o "$work/$1.kbc"
    "$compiler" compile "$source_dir/main.kn" -o "$work/$1-repeat.kbc"
    cmp "$work/$1.kbc" "$work/$1-repeat.kbc"
    mv "$source_dir" "$work/hidden sources"
    "$compiler" execute "$work/$1.kbc" > "$work/actual"
    mv "$work/hidden sources" "$source_dir"
    diff -u "$work/expected" "$work/actual"
}
reject() {
    count=$((count + 1))
    printf '%s\n' "$2" > "$source_dir/main.kn"
    if "$compiler" "$4" "$source_dir/main.kn" > "$work/actual" 2> "$work/error"; then
        printf 'Unexpected module success: %s\n' "$1" >&2; exit 1
    fi
    grep -F "$3" "$work/error" > /dev/null
    if [ "$4" = run ]; then
        "$compiler" compile "$source_dir/main.kn" -o "$work/$1.kbc"
        if "$compiler" execute "$work/$1.kbc" > "$work/actual" 2> "$work/bytecode-error"; then exit 1; fi
        diff -u "$work/error" "$work/bytecode-error"
    fi
}
cat > "$source_dir/math.kn" <<'SOURCE'
let secret = 40;
export let answer = 42;
export var counter = 0;
export fn add(a, b) { return a + b; }
export fn next() { counter = counter + 1; return counter; }
export fn fail() { return 1 / 0; }
fn main() { print("unexpected imported main"); }
SOURCE
cat > "$source_dir/left.kn" <<'SOURCE'
import "math.kn" as math;
export let shared = math;
export fn value() { return math.next(); }
SOURCE
cat > "$source_dir/right.kn" <<'SOURCE'
import "./math.kn" as math;
export fn value() { return math.next(); }
SOURCE
accept qualified 'import "math.kn" as math; fn main(){print(math.add(20,22));print(math.answer);}' '42\n42'
accept isolation 'let secret=3;import "math.kn" as math;print(secret);' '3'
accept diamond 'import "left.kn" as left;import "right.kn" as right;print(left.value());print(right.value());print(left.shared.counter);' '1\n2\n2'
accept module_value 'import "math.kn" as first;import "./math.kn" as second;print(first==second);print(type_of(first));print(first);' 'true\nmodule\n<module>'
accept function_value 'import "math.kn" as math;let add=math.add;print(add(1,2));' '3'
accept live_binding 'import "math.kn" as math;let before=math.counter;math.next();print(before);print(math.counter);' '0\n1'
mkdir "$source_dir/nested"
printf '%s\n' 'import "../math.kn" as math;export fn value(){return math.answer;}' > "$source_dir/nested/entry.kn"
accept relative 'import "nested/entry.kn" as entry;print(entry.value());' '42'
printf '%s\n' 'print("initialized");export fn value(){return 5;}' > "$source_dir/once.kn"
accept once 'import "once.kn" as a;import "./once.kn" as b;print(a.value()+b.value());' 'initialized\n10'
ln -s math.kn "$source_dir/linked.kn"
accept symbolic_path 'import "math.kn" as a;import "linked.kn" as b;print(a==b);' 'true'
reject private 'import "math.kn" as math;print(math.secret);' 'not exported' run
reject unknown_member 'import "math.kn" as math;print(math.missing);' 'not exported' run
reject inherited_builtin 'import "math.kn" as math;math.print(1);' 'not exported' run
reject duplicate_alias 'import "math.kn" as math;import "math.kn" as math;' 'name already defined' run
reject alias_collision 'let math=1;import "math.kn" as math;' 'name already defined' run
reject immutable_alias 'import "math.kn" as math;math=1;' 'immutable binding' run
reject member_type 'let math=1;print(math.answer);' 'member access requires a module' run
reject error_source 'import "math.kn" as math;math.fail();' '/math.kn:6:29: error: division by zero' run
reject missing 'import "missing.kn" as absent;' 'cannot resolve module' check
reject extension 'import "math.txt" as math;' 'end in .kn' check
reject absolute 'import "/math.kn" as math;' 'must be relative' check
reject missing_alias 'import "math.kn";' "expected 'as'" check
reject nested_import 'fn main(){import "math.kn" as math;}' 'module top level' check
reject conditional_import 'if(true)import "math.kn" as math;' 'module top level' check
reject nested_export 'fn main(){export let x=1;}' 'module top level' check
reject invalid_export 'export print(1);' 'requires fn, let, or var' check
reject member_assignment 'import "math.kn" as math;math.counter=1;' "expected ';'" check
reject self_cycle 'import "./main.kn" as self;' 'cyclic import' check
printf '%s\n' 'import "cycle-b.kn" as b;' > "$source_dir/cycle-a.kn"
printf '%s\n' 'import "cycle-a.kn" as a;' > "$source_dir/cycle-b.kn"
reject cycle 'import "cycle-a.kn" as a;' 'cyclic import' check
printf '%s\n' 'export fn broken( {}' > "$source_dir/broken.kn"
reject parser_source 'import "broken.kn" as broken;' '/broken.kn:1:' check
# The entry file counts toward the shared 64-module limit.
i=1
while [ "$i" -lt 63 ]; do
    next=$((i + 1))
    printf 'import "limit-%s.kn" as next;\n' "$next" > "$source_dir/limit-$i.kn"
    i=$next
done
printf 'print("module limit accepted");\n' > "$source_dir/limit-63.kn"
accept module_limit 'import "limit-1.kn" as chain;' 'module limit accepted'
printf 'import "limit-64.kn" as next;\n' > "$source_dir/limit-63.kn"
printf ';\n' > "$source_dir/limit-64.kn"
reject module_overflow 'import "limit-1.kn" as chain;' 'module limit exceeded' check
printf 'PASS: %s module cases, isolated namespaces, source-free bytecode, deterministic output, and diagnostic parity\n' "$count"
