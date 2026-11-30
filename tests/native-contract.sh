#!/bin/sh
# ==========================================================================
# KELORIN / Native compiler report acceptance
#
# File     : tests/native-contract.sh
# Purpose  : Validate report versions, value shapes and assembly byte ceilings.
# Contract : Invalid reports never publish artifacts or invoke another emitter.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler="$root/build/kelorin"
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
printf 'fn main() {}\n' > "$work/input.kn"
fixture() {
    cat > "$work/compiler-$count.kn" <<'SOURCE'
export fn native_imports(source, path) {
    let report = map(); map_set(report, "ok", true); map_set(report, "imports", []);
    return report;
}
export fn native_graph(units, edges, target) {
    let report = map(); map_set(report, "ok", true);
    map_set(report, "profile", 3); map_set(report, "target", target);
SOURCE
    cat >> "$work/compiler-$count.kn"
    printf 'return report; }\n' >> "$work/compiler-$count.kn"
    "$compiler" compile "$work/compiler-$count.kn" -o "$work/compiler-$count.kbc"
}
reject() {
    if "$compiler" "--compiler-bytecode=$work/compiler-$count.kbc" native emit "$work/input.kn" --target=x86_64-linux -o "$work/output-$count.s" > "$work/out" 2> "$work/err"; then exit 1; fi
    grep -F "$1" "$work/err" > /dev/null
    test ! -e "$work/output-$count.s"
    count=$((count + 1))
}
fixture <<'SOURCE'
map_set(report, "profile", 2); map_set(report, "assembly", ".text\n");
SOURCE
reject 'invalid native compiler contract'
fixture <<'SOURCE'
map_set(report, "target", "different"); map_set(report, "assembly_parts", [".text"]);
SOURCE
reject 'invalid native compiler contract'
fixture <<'SOURCE'
map_set(report, "assembly", ".text\n");
SOURCE
reject 'did not return assembly fragments'
fixture <<'SOURCE'
map_set(report, "assembly_parts", [true]);
SOURCE
reject 'invalid native assembly fragment'
fixture <<'SOURCE'
map_set(report, "assembly_parts", [".text", "# KELORIN"]);
SOURCE
"$compiler" "--compiler-bytecode=$work/compiler-$count.kbc" native emit "$work/input.kn" --target=x86_64-linux -o "$work/output-$count.s" > /dev/null
printf '.text\n# KELORIN\n' > "$work/expected.s"
cmp "$work/output-$count.s" "$work/expected.s"
count=$((count + 1))

# The output budget includes the newline appended to each fragment.

fixture <<'SOURCE'
var text = "#"; var i = 0;
while (i < 15) { text = text + text; i = i + 1; }
let part = text_slice(text, 0, 32767); let parts = []; i = 0;
while (i < 32) { list_append(parts, part); i = i + 1; }
map_set(report, "assembly_parts", parts);
SOURCE
"$compiler" "--compiler-bytecode=$work/compiler-$count.kbc" native emit "$work/input.kn" --target=x86_64-linux -o "$work/output-$count.s" > /dev/null
test "$(wc -c < "$work/output-$count.s" | tr -d ' ')" -eq 1048576
count=$((count + 1))
fixture <<'SOURCE'
var text = "#"; var i = 0;
while (i < 15) { text = text + text; i = i + 1; }
let part = text_slice(text, 0, 32767); let parts = []; i = 0;
while (i < 32) { list_append(parts, part); i = i + 1; }
list_append(parts, ""); map_set(report, "assembly_parts", parts);
SOURCE
reject 'invalid native assembly size or encoding'
printf 'PASS: %s native compiler contract checks\n' "$count"
