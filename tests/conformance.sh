#!/bin/sh
# ==========================================================================
# KELORIN / Conformance
#
# File     : tests/conformance.sh
# Purpose  : Verify conformance contracts and regression behavior.
# Scope    : Independent, general-purpose Kelorin development.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
temporary=$(mktemp -d)
trap 'rm -r "$temporary"' EXIT HUP INT TERM
count=0

accept() {
    count=$((count + 1))
    name=$1
    printf '%s\n' "$2" > "$temporary/$name.kn"
    printf '%b\n' "$3" > "$temporary/expected"
    "$compiler" run "$temporary/$name.kn" > "$temporary/actual"
    diff -u "$temporary/expected" "$temporary/actual"
    "$compiler" compile "$temporary/$name.kn" -o "$temporary/$name.kbc"
    "$compiler" execute "$temporary/$name.kbc" > "$temporary/actual"
    diff -u "$temporary/expected" "$temporary/actual"
    "$compiler" compile "$temporary/$name.kn" -o "$temporary/$name-repeat.kbc"
    cmp "$temporary/$name.kbc" "$temporary/$name-repeat.kbc"
}

reject() {
    count=$((count + 1))
    printf '%b\n' "$2" > "$temporary/$1.kn"
    if "$compiler" run "$temporary/$1.kn" > "$temporary/out" 2> "$temporary/error"; then
        printf 'Unexpected success: %s\n' "$1" >&2; exit 1
    fi
    grep -F "$3" "$temporary/error" > /dev/null
}

accept text_length 'print(length(""));print(length("Kelorin"));print(length("世界"));print(length("é"));print(length("é"));print(length("😀"));' '0\n7\n2\n1\n2\n1'
accept type_names 'let empty;fn f(){}print(type_of(empty));print(type_of(1));print(type_of(true));print(type_of("x"));print(type_of(f));print(type_of(length));' 'unit\ninteger\nboolean\ntext\nfunction\nfunction'
accept assertions 'print(assert(true));let measure=length;print(measure("abc"));' 'unit\n3'
reject length_type 'length(12);' 'length requires text'
reject length_arity 'length();' 'length expects 1 argument'
reject type_arity 'type_of(1,2);' 'type_of expects 1 argument'
reject assertion_false 'assert(false);' 'assertion failed'
reject assertion_type 'assert(1);' 'assert requires a boolean'
reject assertion_arity 'assert();' 'assert expects 1 argument'
accept function 'fn double(x) { return x * 2; } fn main() { print(double(21)); }' '42'
accept precedence 'print(2 + 3 * 4); print((2 + 3) * 4);' '14\n20'
accept loop 'var total=0; var n=1; while(n<=4){total=total+n;n=n+1;} if(total==10){print(true);}else{print(false);}' 'true'
accept short_circuit 'print(false && (1 / 0 == 0)); print(true || (1 / 0 == 0));' 'false\ntrue'
accept concatenate 'print("hello\n" + "world");' 'hello\nworld'
accept divide 'print(-7/3);print(-7%3);' '-2\n-1'
accept scope 'let a=1; {let a=2; print(a);} print(a);' '2\n1'
accept recursion 'fn fact(n){if(n<=1)return 1;return n*fact(n-1);}print(fact(8));' '40320'
accept nested 'fn outer(a){fn inner(b){return a+b;}return inner(3);}print(outer(4));' '7'
accept closure 'fn outer(a){fn inner(b){return a+b;}return inner;}let f=outer(4);print(f(8));' '12'
accept unicode 'print("Kelorin — 世界 — مرحبا");' 'Kelorin — 世界 — مرحبا'
accept booleans 'print(!false);print(true==false);print("a"=="a");' 'true\nfalse\ntrue'
accept minimum 'print(-9223372036854775808);print(9223372036854775807);' '-9223372036854775808\n9223372036854775807'
accept unit 'let a;print(a);fn empty(){return;}print(empty());' 'unit\nunit'
accept order 'var a=0;fn inc(){a=a+1;return a;}print(inc()*10+inc());' '12'
accept assignment 'var a=0;var b=0;print(a=b=4);print(a+b);' '4\n8'
reject immutable 'let n=1;n=2;' 'immutable'
reject mismatch 'print(1+true);' 'integer operands'
reject arity 'fn one(x){return x;}print(one());' 'expects 1 arguments'
reject semicolon 'print(1)' "expected ';'"
reject outside 'return 3;' ':1:1: error:'
reject newline 'print("first\nsecond");' 'unescaped line break'
reject zero 'print(1/0);' 'division by zero'
reject overflow 'print(9223372036854775807+1);' 'integer overflow'
reject underflow 'print(-9223372036854775808-1);' 'integer overflow'
reject product 'print(9223372036854775807*2);' 'integer overflow'
reject negative_product 'print(-9223372036854775808 * -1);' 'integer overflow'
reject negation 'print(-(-9223372036854775808));' 'integer overflow'
reject division_overflow 'print(-9223372036854775808 / -1);' 'integer overflow'
reject boolean_condition 'if(1)print(1);' 'boolean'
reject logical_rhs 'print(true && 2);' 'boolean'
reject unknown 'print(missing);' 'undefined name'
reject duplicate 'let a=1;let a=2;' 'already defined'
reject parameter 'fn f(a,a){return a;}' 'duplicate parameter'
reject call_limit 'fn f(){return f();}f();' 'call depth limit'
accept long_loop 'var i=0;while(i<1000000){i=i+1;}print(i);' '1000000'
accept deep_recursion 'fn depth(n){if(n==0)return 0;return 1+depth(n-1);}print(depth(1500));' '1500'
KELORIN_STEP_LIMIT=1000000; export KELORIN_STEP_LIMIT
reject instruction_limit 'while(true){}' 'instruction budget'
KELORIN_STEP_LIMIT=none
reject invalid_step_limit 'print(1);' 'KELORIN_STEP_LIMIT must be a positive integer'
unset KELORIN_STEP_LIMIT
accept reclaimed 'var i=0;while(i<200000){let a=["x"+"y",map()];map_set(a[1],"a",a);i=i+1;}print(i);' '200000'
KELORIN_MEMORY_LIMIT_MIB=8; export KELORIN_MEMORY_LIMIT_MIB
accept reclaimed_small 'var i=0;while(i<200000){let a=["x"+"y",map()];map_set(a[1],"a",a);i=i+1;}print(i);' '200000'
reject retained 'let all=[];while(true){let a=map();map_set(a,"k",all);list_append(all,[a,[1,2,3]]);}' 'limit exceeded'
unset KELORIN_MEMORY_LIMIT_MIB
reject malformed_escape 'print("\\q");' 'unknown string escape'
reject literal 'print(9223372036854775808);' 'out of range'
printf '\377' > "$temporary/encoding.kn"
if "$compiler" check "$temporary/encoding.kn" 2> "$temporary/error"; then exit 1; fi
grep -F 'UTF-8' "$temporary/error" > /dev/null
printf 'broken' > "$temporary/broken.kbc"
if "$compiler" execute "$temporary/broken.kbc" 2> "$temporary/error"; then exit 1; fi
grep -F 'unsupported bytecode' "$temporary/error" > /dev/null
printf 'keep this output' > "$temporary/protected.kbc"
if "$compiler" compile "$root/examples/hello.kn" -o "$temporary/protected.kbc" 2> "$temporary/error"; then exit 1; fi
test "$(cat "$temporary/protected.kbc")" = 'keep this output'
printf 'PASS: %s conformance cases, source/bytecode parity, deterministic output, encoding, malformed input, overwrite protection\n' "$count"
