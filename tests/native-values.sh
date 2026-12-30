#!/bin/sh
# ==========================================================================
# KELORIN / Native dynamic value acceptance
#
# File     : tests/native-values.sh
# Purpose  : Verify tagged values, globals, outcomes and native compiler parts.
# Contract : Compare observable behavior with the VM and preserve failure output.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native values %s\n' "$1"; }
case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native value execution requires an x86-64 target host.\n'; exit 0 ;;
esac
compare_file() {
    "$compiler" native build "$1" -o "$work/program-$count" > /dev/null
    "$work/program-$count" > "$work/native.out"
    "$compiler" run "$1" > "$work/vm.out"
    cmp "$work/native.out" "$work/vm.out"
    passed "$2"
}
compare() { cat > "$work/input-$count.kn"; compare_file "$work/input-$count.kn" "$1"; }

compare non_capturing_functions <<'SOURCE'
fn add(a, b) { return a + b; }
fn apply(op, a, b) { return op(a, b); }
fn main() {
    let f = add;
    assert(type_of(f) == "function");
    assert(f == add);
    print(f(2, 3));
    print(apply(add, 4, 5));
}
SOURCE

compare nested_values <<'SOURCE'
fn identity(value) { return value; }
fn empty() { return; }
fn implicit() {}
fn select(flag, first, second) { if (flag) { return first; } return second; }
fn main() {
    let m = map(); let a = [1, true, "世界", bytes([0,255]), [7], m, empty()];
    map_set(m,"self",m); map_set(m,"list",a);
    assert(a[5]==m); assert(m["self"]==m); assert(m["list"]==a);
    assert(identity(a)==a); assert(identity(m)==m);
    assert(identity(bytes([0,255]))==a[3]); assert(identity(true));
    assert(identity(1)==1); assert(identity("世界")==a[2]); assert(empty()==implicit());
    assert(a[6]==implicit()); print(type_of(a[6])); print(type_of(a[5])); print(type_of(a[3]));
    print(a[4][0]); print(a[2][1]); list_set(a,0,"replaced"); print(a[0]);
    map_set(m,"list",false); assert(!m["list"]);
    let b=identity([]); list_append(b,a); list_append(b,empty());
    assert(list_pop(b)==empty()); assert(list_pop(b)==a);
    print(select(true,"chosen",false)); print(select(false,"unused",42));
    var dynamic=identity(1); dynamic="text"; print(dynamic); dynamic=[false]; assert(!dynamic[0]);
}
SOURCE
compare outcomes <<'SOURCE'
fn echo(value) { return value; }
fn nothing() {}
fn main() {
    let success=result_ok(["世界",nothing()]); let failure=result_error("missing","No value is available.");
    assert(result_is_ok(echo(success))); assert(!result_is_ok(echo(failure)));
    assert(echo(success)==success); assert(result_ok(1)!=result_ok(1));
    print(result_value(success)[0]); print(type_of(result_value(success)[1]));
    print(result_code(failure)); print(result_message(failure)); print(type_of(success)); print(type_of(nothing()));
    print(result_value(result_value(result_ok(result_ok(17)))));
}
SOURCE
compare utf8_boundaries <<'SOURCE'
fn main() {
    let valid=[[],[1],[127],[194,128],[223,191],[224,160,128],[237,159,191],[238,128,128],
        [239,191,191],[240,144,128,128],[244,143,191,191],[65,195,169,228,184,150,240,159,153,130]];
    var i=0;
    while(i<length(valid)) {
        let raw=bytes(valid[i]); let decoded=bytes_to_text(raw); assert(result_is_ok(decoded));
        let text=result_value(decoded); assert(bytes_from_text(text)==raw); print(length(text)); i=i+1;
    }
    let invalid=[[0],[65,0],[128],[191],[192,128],[193,191],[194],[194,127],[194,192],
        [224,159,191],[224,160],[237,160,128],[239,191],[240,143,191,191],[244,144,128,128],
        [245,128,128,128],[255],[240],[240,144],[240,144,128],[240,144,128,65],[65,128]];
    i=0;
    while(i<length(invalid)) {
        let decoded=bytes_to_text(bytes(invalid[i])); assert(!result_is_ok(decoded));
        print(result_code(decoded)); print(result_message(decoded)); i=i+1;
    }
    let source=bytes([195,169]); let before=bytes_to_list(source);
    let text=result_value(bytes_to_text(source)); assert(source==bytes(before)); assert(length(text)==1);
    print(text); print(length(source));
}
SOURCE
compare transformations <<'SOURCE'
fn main() {
    let m=map(); map_set(m,"first",1); map_set(m,"世界",true);
    let keys=map_keys(m); map_remove(m,"first"); map_set(m,"last",[]);
    assert(length(keys)==2); assert(keys[0]=="first"); assert(keys[1]=="世界");
    assert(text_join(keys," / ")=="first / 世界"); assert(text_join(map_keys(m),",")=="世界,last");
    assert(text_join([],"世界")==""); assert(text_join([""],"x")=="");
    assert(text_join(["","",""],"é")=="éé");
    let joined=text_join(["A","世界","🙂"],"é"); print(joined); print(length(joined)); print(length(bytes_from_text(joined)));
    let many=[]; var i=0; while(i<100) { list_append(many,"ab"); i=i+1; }
    assert(length(text_join(many,","))==299);
}
SOURCE
compare evaluation_order <<'SOURCE'
var events=[];
fn record(value) { list_append(events,value); return value; }
fn pair(a,b) { return [a,b]; }
fn main() {
    let p=pair(record("first"),record("second")); list_set(p,record(0),record(true)); assert(p[0]);
    let m=map(); map_set(m,record("key"),record(p)); assert(m["key"]==p); assert(length(events)==6);
    print(events[0]); print(events[1]); print(events[2]); print(events[3]);
    var flag=false; assert(!(false && (flag=true))); assert(true || (flag=true)); assert(!flag);
}
SOURCE
mkdir "$work/modules"
cat > "$work/modules/shared.kn" <<'SOURCE'
export var events=[];
fn start() { list_append(events,"shared"); return "世界"; }
export let greeting=start();
export fn record(value) { list_append(events,value); return value; }
export fn replace(value) { events=value; return events; }
let private=3;
SOURCE
printf 'import "shared.kn" as shared; export let value=shared.record("left");\n' > "$work/modules/left.kn"
printf 'import "shared.kn" as shared; export let value=shared.record("right");\n' > "$work/modules/right.kn"
cat > "$work/modules/main.kn" <<'SOURCE'
import "left.kn" as left;
import "right.kn" as right;
import "shared.kn" as shared;
let final=shared.record("entry"); let unit;
fn main() {
    assert(length(shared.events)==4);
    print(shared.events[0]); print(shared.events[1]); print(shared.events[2]); print(shared.events[3]);
    print(shared.greeting); print(left.value); print(right.value); print(type_of(unit));
    let updated=shared.replace([true]); assert(updated==shared.events); assert(shared.events[0]);
}
SOURCE
compare_file "$work/modules/main.kn" dependency_initialization

# Dynamic errors must exit normally and retain the same preceding effects.

failure() {
    printf '%s\n' "$1" > "$work/failure-$count.kn"
    "$compiler" native build "$work/failure-$count.kn" -o "$work/failure-$count" > /dev/null
    status=0
    "$work/failure-$count" > "$work/native.out" 2> "$work/native.err" || status=$?
    test "$status" -eq 1
    grep -F "$2" "$work/native.err" > /dev/null
    if "$compiler" run "$work/failure-$count.kn" > "$work/vm.out" 2> "$work/vm.err"; then exit 1; fi
    cmp "$work/native.out" "$work/vm.out"
    passed "$2"
}
failure 'fn f(x) { return x==1; } fn main() { f(true); }' 'incompatible type'
failure 'fn f(x) { return x*2; } fn main() { f(true); }' 'incompatible type'
failure 'fn f(x) { return -x; } fn main() { f("x"); }' 'incompatible type'
failure 'fn f(x) { return !x; } fn main() { f(1); }' 'incompatible type'
failure 'fn f(x) { if(x) {} } fn main() { f(1); }' 'incompatible type'
failure 'fn f(x) { length(x); } fn main() { f(1); }' 'incompatible type'
failure 'fn f(x) { return x+1; } fn main() { f("x"); }' 'incompatible type'
failure 'fn f(x) { return x[0]; } fn main() { f(true); }' 'incompatible type'
failure 'fn f(x) { return x[true]; } fn main() { f([]); }' 'incompatible type'
failure 'fn f(x) { return x[0]; } fn main() { f(map()); }' 'incompatible type'
failure 'fn main() { text_join([true],","); }' 'incompatible type'
failure 'fn main() { bytes([true]); }' 'byte values must be integers'
failure 'fn main() { bytes([[]]); }' 'byte values must be integers'
failure 'fn main() { result_value(result_error("x","failed")); }' 'result accessor'
failure 'fn main() { result_code(result_ok(1)); }' 'result accessor'
failure 'fn main() { result_message(result_ok(1)); }' 'result accessor'
failure 'fn main() { result_error("","failed"); }' 'incompatible type'
failure 'let first=second; let second=1; fn main() {}' 'global binding is not initialized'
failure 'let first=first; fn main() {}' 'global binding is not initialized'
failure 'fn bad() { return true; } fn later() { print("later evaluated"); return 1; } fn main() { bytes_slice(bytes([]),bad(),later()); }' 'incompatible type'
reject() {
    printf '%s\n' "$1" > "$work/rejected-$count.kn"
    if "$compiler" native emit "$work/rejected-$count.kn" -o "$work/rejected-$count.s" > "$work/out" 2> "$work/err"; then exit 1; fi
    grep -F "$2" "$work/err" > /dev/null
    test ! -e "$work/rejected-$count.s"
    passed "$2"
}
reject 'let value=1; fn main() { value=2; }' 'immutable binding'
reject 'let value=1; fn value() {} fn main() {}' 'unique, unexported'
reject 'fn main() { let print=1; }' 'cannot shadow'
compare_file "$root/examples/native/compiler/main.kn" production_frontend
cp "$work/program-$((count - 1))" "$work/standalone"
(cd / && "$work/standalone") > "$work/moved.out"
cmp "$work/moved.out" "$work/vm.out"
passed source_free_frontend_execution
compare_file "$root/examples/native/compiler/corpus.kn" production_frontend_corpus
compare_file "$root/examples/native/compiler/backend.kn" production_bytecode_backend
LC_ALL=C awk 'NR > 1 { printf "%c", $1 }' "$work/native.out" > "$work/native-produced.kbc"
"$compiler" execute "$work/native-produced.kbc" > "$work/executed.out"
printf '42\n' > "$work/expected.out"
cmp "$work/executed.out" "$work/expected.out"
passed native_produced_bytecode_execution
: > "$work/globals.kn"
i=0
while [ "$i" -lt 128 ]; do printf 'let global%s=%s;\n' "$i" "$i" >> "$work/globals.kn"; i=$((i+1)); done
printf 'fn main() { print(global127); }\n' >> "$work/globals.kn"
compare_file "$work/globals.kn" exact_global_capacity
printf 'let extra=0;\n' >> "$work/globals.kn"
if "$compiler" native emit "$work/globals.kn" -o "$work/globals.s" > "$work/out" 2> "$work/err"; then exit 1; fi
grep -F '128 globals' "$work/err" > /dev/null
test ! -e "$work/globals.s"
passed global_capacity_rejection
compare join_capacity <<'SOURCE'
fn main() {
    var value="x"; var i=0; while(i<25) { value=value+value; i=i+1; }
    let joined=text_join([value,value],""); assert(length(joined)==67108864); print(length(joined));
}
SOURCE
failure 'fn main() { var x="x"; var i=0; while(i<25) { x=x+x; i=i+1; } text_join([x,x],"!"); }' 'string length limit exceeded'
printf 'PASS: %s native value acceptance checks\n' "$count"
