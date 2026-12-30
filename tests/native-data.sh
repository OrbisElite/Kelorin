#!/bin/sh
# ==========================================================================
# KELORIN / Native data acceptance
#
# File     : tests/native-data.sh
# Purpose  : Verify native data behavior against bytecode execution.
# Contract : Isolated artifacts, exact output comparisons, negative boundaries.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native data %s\n' "$1"; }

case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native data execution requires an x86-64 target host.\n'; exit 0 ;;
esac

# Run one built program directly, or its source through the virtual machine.

execute() {
    case "$1" in
        native) "$work/$2" ;;
        *) "$compiler" run "$work/$2.kn" ;;
    esac
}

compare() {
    name=$1
    cat > "$work/$name.kn"
    "$compiler" native build "$work/$name.kn" -o "$work/$name" > /dev/null
    "$work/$name" > "$work/native.out"
    "$compiler" run "$work/$name.kn" > "$work/vm.out"
    cmp "$work/native.out" "$work/vm.out"
    passed "$name"
}

compare unicode <<'SOURCE'
fn main() {
    let text = "Aé世界🙂Z";
    print(length(text)); print(length(bytes_from_text(text)));
    print(text[0]); print(text[1]); print(text[4]); print(text[5]);
    print(text_slice(text, 0, 0)); print(text_slice(text, 6, 6));
    print(text_slice(text, 0, 6)); print(text_slice(text, 1, 5));
    print(text_contains(text, "")); print(text_contains(text, "世界🙂"));
    print(text_contains(text, "🙂Zx")); print(text_contains(text, "不存在"));
    print(text_contains("", "")); print(text_contains("", "x"));
    print("" == ""); print("" != ""); print("x" == "");
    let combined = text_slice(text, 0, 2) + text_slice(text, 2, 6);
    assert(combined == text); print(combined);
    var changing = ""; changing = changing + "é"; changing = changing + "🙂";
    print(length(changing)); print(changing);
    print(type_of(text)); print(type_of(1)); print(type_of(false));
}
SOURCE

compare bytes <<'SOURCE'
fn main() {
    let value = bytes([0, 1, 127, 128, 255]);
    print(length(value)); print(value[0]); print(value[4]);
    assert(value == bytes([0, 1, 127, 128, 255]));
    assert(value != bytes([0, 1, 127, 128, 254]));
    assert(bytes([]) == bytes([]));
    assert(bytes_slice(value, 0, 0) == bytes([]));
    assert(bytes_slice(value, 5, 5) == bytes([]));
    let converted = bytes_to_list(value);
    print(converted[0]); print(converted[4]); print(length(converted));
    list_set(converted, 0, 9); assert(value[0] == 0);
    let source = [65, 66]; let copy = bytes(source);
    list_set(source, 0, 90); assert(copy[0] == 65);
    print(bytes_from_text("é")[1]); print(type_of(value));
    assert(bytes_slice(bytes_from_text("é"), 1, 2) == bytes([169]));
}
SOURCE

compare lists <<'SOURCE'
fn main() {
    let empty = []; let alias = empty; let distinct = [];
    assert(empty == alias); assert(empty != distinct);
    var i = 0;
    while (i < 1000) { list_append(alias, i * 3 - 100); i = i + 1; }
    print(length(empty)); print(empty[999]);
    list_set(alias, 0, -9223372036854775808); print(empty[0]);
    print(list_pop(alias)); print(length(empty));
    let nested = [1 + list_pop(alias), list_pop(alias) + 2];
    print(nested[0]); print(nested[1]);
    print(type_of(empty));
    var replacement = [9]; replacement = empty;
    assert(replacement == alias);
}
SOURCE

compare maps <<'SOURCE'
fn main() {
    let values = map(); let alias = values;
    assert(values == alias); assert(values != map());
    map_set(values, "", -1); map_set(values, "世界", 10);
    map_set(values, "a", 1); map_set(values, "b", 2); map_set(values, "c", 3);
    map_set(values, "d", 4); map_set(values, "e", 5); map_set(values, "f", 6);
    map_set(values, "g", 7); map_set(values, "h", 8); map_set(values, "i", 9);
    print(length(alias)); print(values[""]); print(map_get(alias, "世界"));
    map_set(alias, "世界", 99); print(values["世界"]);
    assert(map_remove(values, "")); assert(!map_has(alias, ""));
    assert(map_remove(values, "d")); assert(map_remove(values, "i"));
    assert(!map_remove(values, "missing"));
    print(length(values)); print(values["h"]); print(values["e"]);
    map_set(values, "", 5); print(values[""]); print(type_of(values));
    let key = "世" + "界"; assert(map_has(values, key));
    print(map_get(values, key));
}
SOURCE

compare evaluation <<'SOURCE'
fn main() {
    var count = 0;
    let numbers = [count = count + 1, count = count + 1];
    print(numbers[0]); print(numbers[1]);
    list_set(numbers, count = count - 2, count = count + 7);
    print(numbers[0]); print(count);
    let strings = "a" + ("b" + "c"); print(strings);
    let map_value = map(); map_set(map_value, "x" + "y", list_pop(numbers));
    print(map_value["xy"]); print(length(numbers));
}
SOURCE

compare limits <<'SOURCE'
fn main() {
    var text = "x"; var i = 0;
    while (i < 16) { text = text + text; i = i + 1; }
    assert(length(text) == 65536);
    assert(length(text_slice(text, 0, 65536)) == 65536);
    assert(length(bytes_from_text(text)) == 65536);
    let list = []; i = 0;
    while (i < 4096) { list_append(list, i); i = i + 1; }
    assert(length(list) == 4096); print(list[4095]);
    let converted = bytes_to_list(bytes_from_text(text));
    assert(length(converted) == 65536); print(converted[65535]);
    while (i < 100000) { list_append(list, i); i = i + 1; }
    print(length(list)); print(list[99999]);
    i = 16; while (i < 26) { text = text + text; i = i + 1; }
    assert(length(text) == 67108864); assert(length(text_slice(text, 0, 67108864)) == 67108864);
    print(text[67108863]); print(text_slice(text, 40000000, 40000003));
}
SOURCE

failure() {
    code=$1
    expected=$2
    printf '%s\n' "$code" > "$work/failure-$count.kn"
    "$compiler" native build "$work/failure-$count.kn" -o "$work/failure-$count" > /dev/null
    if "$work/failure-$count" > "$work/out" 2> "$work/err"; then
        printf 'Native failure was accepted\n' >&2; exit 1
    fi
    grep -F "$expected" "$work/err" > /dev/null || { cat "$work/err" >&2; exit 1; }
    if "$compiler" run "$work/failure-$count.kn" > "$work/out" 2> "$work/err"; then
        printf 'Reference failure was accepted\n' >&2; exit 1
    fi
    passed "$expected"
}
failure 'fn main() { let x = [1]; print(x[-1]); }' 'index out of range'
failure 'fn main() { let x = [1]; print(x[1]); }' 'index out of range'
failure 'fn main() { print("é"[1]); }' 'index out of range'
failure 'fn main() { print(bytes([0])[1]); }' 'index out of range'
failure 'fn main() { list_set([], 0, 1); }' 'index out of range'
failure 'fn main() { list_pop([]); }' 'cannot pop an empty list'
failure 'fn main() { bytes([-1]); }' 'byte values must be integers'
failure 'fn main() { bytes([256]); }' 'byte values must be integers'
failure 'fn main() { text_slice("é", 0, 2); }' 'slice bounds out of range'
failure 'fn main() { bytes_slice(bytes([1]), -1, 0); }' 'slice bounds out of range'
failure 'fn main() { bytes_slice(bytes([1]), 1, 0); }' 'slice bounds out of range'
failure 'fn main() { print(map_get(map(), "absent")); }' 'map key does not exist'
failure 'fn main() { var s = "x"; var i = 0; while (i < 27) { s = s + s; i = i + 1; } }' 'string length limit exceeded'

# The list stops exactly at its ceiling; passing one value avoids filling memory.

cat > "$work/list-capacity.kn" <<'SOURCE'
fn fill(a, value) { var i = 0; while (i < 16777216) { list_append(a, value); i = i + 1; } print(length(a)); list_append(a, value); }
fn main() { fill([], 7); }
SOURCE
"$compiler" native build "$work/list-capacity.kn" -o "$work/list-capacity" > /dev/null
for mode in native bytecode; do
    if execute "$mode" list-capacity > "$work/out" 2> "$work/err"; then exit 1; fi
    test "$(cat "$work/out")" = 16777216
    grep -F 'collection size limit exceeded' "$work/err" > /dev/null
done
passed exact_list_capacity

# Retained storage beyond the memory limit ends with a diagnostic in both paths.

cat > "$work/retained.kn" <<'SOURCE'
fn main() {
    var s = "x"; var i = 0; let kept = [];
    while (i < 15) { s = s + s; i = i + 1; }
    i = 0;
    while (i < 3000) { list_append(kept, text_slice(s, 0, length(s))); i = i + 1; }
}
SOURCE
"$compiler" native build "$work/retained.kn" -o "$work/retained" > /dev/null
for mode in native bytecode; do
    if (KELORIN_MEMORY_LIMIT_MIB=64; export KELORIN_MEMORY_LIMIT_MIB; execute "$mode" retained) \
        > "$work/out" 2> "$work/err"; then exit 1; fi
    grep -F 'memory limit exceeded' "$work/err" > /dev/null
done
passed retained_storage_exhaustion

reject() {
    printf '%s\n' "$1" > "$work/reject-$count.kn"
    if "$compiler" native emit "$work/reject-$count.kn" -o "$work/reject-$count.s" > "$work/out" 2> "$work/err"; then exit 1; fi
    grep -F "$2" "$work/err" > /dev/null || { cat "$work/err" >&2; exit 1; }
    test ! -e "$work/reject-$count.s"
    passed "compile rejection $2"
}
compare heterogeneous_text <<'SOURCE'
fn main() { let a = ["text"]; }
SOURCE
compare heterogeneous_boolean <<'SOURCE'
fn main() { list_append([], true); }
SOURCE
compare nested_map <<'SOURCE'
fn main() { map_set(map(), "key", []); }
SOURCE
reject 'fn main() { map_get(map(), 1); }' 'text operands'
reject 'fn main() { var a = "text"; a = 1; }' 'text operands'
reject 'fn main() { print(bytes([1])); }' 'print accepts'
reject 'fn main() { length(1); }' 'length requires'
reject 'fn main() { let length = 1; }' 'cannot shadow functions'
compare nested_list <<'SOURCE'
fn main() { let a = [[1]]; }
SOURCE
failure 'fn main() { let a = map(); print(a[0]); }' 'incompatible type'
compare text_argument <<'SOURCE'
fn f(x) { return 1; } fn main() { f("text"); }
SOURCE

printf 'PASS: %s native data acceptance checks\n' "$count"
