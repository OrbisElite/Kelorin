#!/bin/sh
# ==========================================================================
# KELORIN / Data
#
# File     : tests/data.sh
# Purpose  : Verify reference semantics, collection bounds, Unicode, and
#            bytecode parity.
# Scope    : Independent, general-purpose Kelorin development.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
accept() {
    count=$((count + 1))
    printf '%s\n' "$2" > "$work/$1.kn"
    printf '%b\n' "$3" > "$work/expected"
    "$compiler" check "$work/$1.kn"
    "$compiler" run "$work/$1.kn" > "$work/actual"
    diff -u "$work/expected" "$work/actual"
    "$compiler" compile "$work/$1.kn" -o "$work/$1.kbc"
    "$compiler" execute "$work/$1.kbc" > "$work/actual"
    diff -u "$work/expected" "$work/actual"
    "$compiler" compile "$work/$1.kn" -o "$work/$1-repeat.kbc"
    cmp "$work/$1.kbc" "$work/$1-repeat.kbc"
}
reject() {
    count=$((count + 1))
    printf '%s\n' "$2" > "$work/$1.kn"
    if "$compiler" run "$work/$1.kn" > "$work/actual" 2> "$work/error"; then
        printf 'Unexpected data success: %s\n' "$1" >&2; exit 1
    fi
    grep -F "$3" "$work/error" > /dev/null
    if [ "${4:-runtime}" = runtime ]; then
        "$compiler" compile "$work/$1.kn" -o "$work/$1.kbc"
        if "$compiler" execute "$work/$1.kbc" > "$work/actual" 2> "$work/bytecode-error"; then exit 1; fi
        diff -u "$work/error" "$work/bytecode-error"
    fi
}
accept list_literal 'let a=[1,"x",true,[]];print(length(a));print(a[0]);print(a[1]);print(a[2]);print(length(a[3]));print(type_of(a));' '4\n1\nx\ntrue\n0\nlist'
accept nested 'let a=[[1,2],[3,4]];print(a[1][0]);' '3'
accept evaluation 'var n=0;fn next(){n=n+1;return n;}let a=[next(),next()];print(a[0]*10+a[1]);' '12'
accept list_mutation 'let a=[1];let b=a;list_append(b,2);list_set(a,0,4);print(b[0]);print(list_pop(a));print(length(b));' '4\n2\n1'
accept list_identity 'let a=[];let b=a;print(a==b);print(a==[]);' 'true\nfalse'
accept self_reference 'let a=[];list_append(a,a);print(a[0]==a);print(a);' 'true\n<list>'
accept list_growth 'let a=[];var i=0;while(i<1000){list_append(a,i);i=i+1;}assert(length(a)==1000);assert(a[999]==999);while(i>0){i=i-1;assert(list_pop(a)==i);}print(length(a));' '0'
accept functions 'fn f(){return 42;}let a=[f];print(a[0]());' '42'
accept returned_list 'fn f(){return [1,2];}print(f()[1]);' '2'
accept mutation_result 'let a=[0];print(list_append(a,1));print(list_set(a,0,2));' 'unit\nunit'
accept map_basics 'let m=map();map_set(m,"answer",42);print(m["answer"]);print(map_get(m,"answer"));print(length(m));print(type_of(m));print(m);' '42\n42\n1\nmap\n<map>'
accept map_update 'let m=map();map_set(m,"a",1);map_set(m,"a",2);print(length(m));print(m["a"]);' '1\n2'
accept map_membership 'let m=map();print(map_has(m,"a"));print(map_remove(m,"a"));map_set(m,"a",1);print(map_has(m,"a"));print(map_remove(m,"a"));print(length(m));' 'false\nfalse\ntrue\ntrue\n0'
accept map_alias 'let m=map();let alias=m;map_set(alias,"a",true);print(m["a"]);print(m==alias);print(m==map());' 'true\ntrue\nfalse'
accept map_order 'let m=map();map_set(m,"a",1);map_set(m,"b",2);map_set(m,"a",3);print(text_join(map_keys(m),","));map_remove(m,"a");map_set(m,"a",4);print(text_join(map_keys(m),","));' 'a,b\nb,a'
accept map_snapshot 'let m=map();map_set(m,"a",1);let keys=map_keys(m);map_set(m,"b",2);list_set(keys,0,"changed");print(text_join(map_keys(m),","));print(text_join(keys,","));' 'a,b\nchanged'
accept map_clear 'let m=map();map_set(m,"a",1);map_set(m,"b",2);map_set(m,"c",3);map_remove(m,"b");map_remove(m,"c");map_remove(m,"a");assert(length(map_keys(m))==0);map_set(m,"d",4);print(text_join(map_keys(m),","));print(m["d"]);' 'd\n4'
accept map_unit 'let m=map();let value;map_set(m,"a",value);print(map_has(m,"a"));print(m["a"]);' 'true\nunit'
accept map_empty_unicode 'let m=map();map_set(m,"",1);map_set(m,"世界",2);map_set(m,"é",3);map_set(m,"é",4);print(length(m));print(m[""]);print(m["世界"]);' '4\n1\n2'
accept map_cycle 'let m=map();map_set(m,"self",m);print(m["self"]==m);' 'true'
accept nested_map 'let m=map();map_set(m,"values",[4,5]);print(m["values"][1]);' '5'
accept unicode_index 'print("A世界😀"[0]);print("A世界😀"[1]);print("A世界😀"[3]);print(length("é"[1]));' 'A\n世\n😀\n1'
accept unicode_slice 'print(text_slice("A世界😀",1,3));print(text_slice("é",0,1));print(length(text_slice("",0,0)));print(length(text_slice("a",1,1)));' '世界\né\n0\n0'
accept contains 'print(text_contains("世界","界"));print(text_contains("abc",""));print(text_contains("abc","d"));print(text_contains("é","é"));' 'true\ntrue\nfalse\nfalse'
accept split 'let a=text_split(",a,,b,",",");print(length(a));print(text_join(a,"|"));print(length(text_split("",",")));' '5\n|a||b|\n1'
accept split_unicode 'print(text_join(text_split("甲世界乙世界","世界"),"/"));' '甲/乙/'
accept split_overlap 'print(text_join(text_split("aaaaa","aa"),"|"));' '||a'
accept join 'print(length(text_join([],",")));print(text_join(["a"],","));print(text_join(["世","界"],""));' '0\na\n世界'
accept callable 'let append=list_append;let a=[];append(a,1);print(a[0]);print(type_of(map_set));' '1\nfunction'
reject negative_index 'print([1][-1]);' 'index out of bounds'
reject large_index 'print([1][9223372036854775807]);' 'index out of bounds'
reject empty_index 'print([][0]);' 'index out of bounds'
reject index_type 'print([1][true]);' 'index must be an integer'
reject bad_receiver 'print(1[0]);' 'indexing requires'
reject empty_pop 'list_pop([]);' 'cannot pop an empty list'
reject set_bounds 'list_set([1],1,2);' 'index out of bounds'
reject set_type 'list_set([1],"0",2);' 'index must be an integer'
reject append_type 'list_append(1,2);' 'list operation requires a list'
reject append_arity 'list_append([]);' 'expects 2 arguments'
reject immutable_name 'let a=[];a=[];' 'immutable binding'
reject index_assignment 'let a=[1];a[0]=2;' "expected ';'" syntax
reject trailing_comma 'let a=[1,];' 'expected an expression' syntax
reject missing_bracket 'let a=[1;' "expected ']'" syntax
reject map_key_type 'let m=map();map_set(m,1,2);' 'map key must be text'
reject map_read_type 'let m=map();print(m[1]);' 'map key must be text'
reject map_missing 'let m=map();print(m["missing"]);' 'map key does not exist'
reject map_wrong_receiver 'map_get([],"x");' 'map operation requires a map'
reject map_arity 'map(1);' 'expects 0 arguments'
reject map_key_arity 'map_keys();' 'expects 1 arguments'
reject empty_text_index 'print(""[0]);' 'index out of bounds'
reject text_negative 'print("é"[-1]);' 'index out of bounds'
reject slice_negative 'text_slice("a",-1,1);' 'slice bounds out of range'
reject slice_reverse 'text_slice("a",1,0);' 'slice bounds out of range'
reject slice_end 'text_slice("a",0,2);' 'slice bounds out of range'
reject slice_type 'text_slice("a",true,1);' 'slice bounds must be integers'
reject slice_receiver 'text_slice([],0,0);' 'text operation requires text'
reject split_empty 'text_split("a","");' 'separator must not be empty'
reject split_type 'text_split("a",1);' 'text pattern must be text'
reject join_type 'text_join([1],",");' 'requires a list of text'
reject join_receiver 'text_join("x",",");' 'requires a list of text'
reject join_separator 'text_join([],1);' 'separator must be text'
reject contains_type 'text_contains("a",1);' 'text pattern must be text'
reject builtin_collision 'let map=1;' 'already defined'
keys=$(awk 'BEGIN {for(i=0;i<1000;i++)printf "%skey%d",i?",":"",i}')
accept map_resize "let keys=text_split(\"$keys\",\",\");let m=map();var i=0;while(i<length(keys)){map_set(m,keys[i],i);i=i+1;}assert(length(m)==1000);i=0;while(i<1000){assert(m[keys[i]]==i);i=i+1;}i=0;while(i<1000){assert(map_remove(m,keys[i]));i=i+2;}let remaining=map_keys(m);assert(length(remaining)==500);assert(remaining[0]==\"key1\");assert(remaining[499]==\"key999\");print(length(m));" '500'
items=$(awk 'BEGIN {for(i=0;i<256;i++)printf "%s0",i?",":""}')
accept literal_limit "let a=[$items];print(length(a));" '256'
reject literal_overflow "let a=[$items,0];" 'list literal limit exceeded' syntax
commas=$(awk 'BEGIN {for(i=0;i<65535;i++)printf ","}')
accept collection_limit "let a=text_split(\"$commas\",\",\");print(length(a));" '65536'
accept beyond_literal_sizes "let a=text_split(\"$commas\",\",\");list_append(a,\"\");print(length(a));print(length(text_join(a,\"xx\")));" '65537\n131072'
reject collection_overflow 'let a=[];while(true){list_append(a,0);}' 'collection size limit exceeded'
reject text_limit 'var a="x";while(true){a=a+a;}' 'string length limit exceeded'
# Module ownership is preserved when an exported collection is shared.
printf '%s\n' 'export let items=[];export fn add(value){list_append(items,value);}' > "$work/store.kn"
accept module_data 'import "store.kn" as store;store.add(7);print(store.items[0]);list_append(store.items,9);print(length(store.items));' '7\n2'
printf 'PASS: %s data cases, reference identity, growth, bounds, Unicode, source/bytecode parity, and deterministic output\n' "$count"
