#!/bin/sh
# ==========================================================================
# KELORIN / Compatibility
#
# File     : tests/compatibility.sh
# Purpose  : Compare the Rust engine with the preserved C reference.
# Contract : The library uses syntax newer than the reference, so the corpus
#            runs in a copy that holds the library of that time.
# Scope    : Independent, general-purpose Kelorin development.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
active="$root/build/kelorin"
reference="$root/build/kelorin-reference"
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
tree="$work/tree"
mkdir "$tree"
cp -R "$root/tests" "$root/examples" "$root/compiler" "$tree/"
cp -R "$root/bootstrap/library" "$tree/library"
count=0
compare() {
 count=$((count+1))
 source=$1
 "$active" compile "$source" -o "$work/active-$count.kbc"
 "$reference" compile "$source" -o "$work/reference-$count.kbc"
 cmp "$work/active-$count.kbc" "$work/reference-$count.kbc"
 "$active" execute "$work/reference-$count.kbc" > "$work/active.out"
 "$reference" execute "$work/active-$count.kbc" > "$work/reference.out"
 cmp "$work/active.out" "$work/reference.out"
}
for source in "$tree"/examples/*.kn "$tree"/examples/modules/main.kn "$tree"/examples/data/main.kn "$tree"/examples/semantics/main.kn "$tree"/examples/ir/main.kn "$tree"/examples/compiler/main.kn; do
 compare "$source"
done
cat > "$work/closures.kn" <<'SOURCE'
fn counter() { var n=0; fn next(){n=n+1;return n;} return next; }
let next=counter();print(next());print(next());
let a=[];list_append(a,a);assert(a[0]==a);
let m=map();map_set(m,"self",m);assert(m["self"]==m);
let r=result_ok(a);list_append(a,r);assert(result_value(a[1])==a);
print(bytes_from_text("世界")==bytes([228,184,150,231,149,140]));
SOURCE
compare "$work/closures.kn"
cat > "$work/error.kn" <<'SOURCE'
fn divide(x) { return x / 0; }
divide(5);
SOURCE
if "$active" run "$work/error.kn" > "$work/out" 2> "$work/active.error"; then exit 1; fi
if "$reference" run "$work/error.kn" > "$work/out" 2> "$work/reference.error"; then exit 1; fi
cmp "$work/active.error" "$work/reference.error"
printf 'PASS: %s cross-implementation programs; byte-for-byte format-4 output, cross-execution, cyclic values, and runtime diagnostics\n' "$count"

# Reuse the behavioral corpus while comparing every successful compilation.

export KELORIN_ACTIVE="$active" KELORIN_REFERENCE="$reference" KELORIN_COMPARISON="$work"
cat > "$work/compiler" <<'WRAPPER'
#!/bin/sh
set -eu
if [ "$1" = compile ]; then
 "$KELORIN_ACTIVE" "$@"
 compare=$(mktemp -d "$KELORIN_COMPARISON/compare.XXXXXXXX")
 trap 'rm -r "$compare"' EXIT HUP INT TERM
 "$KELORIN_REFERENCE" compile "$2" -o "$compare/reference.kbc"
 cmp "$4" "$compare/reference.kbc"
 printf 'checked\n' >> "$KELORIN_COMPARISON/compilations"
else
 exec "$KELORIN_ACTIVE" "$@"
fi
WRAPPER
chmod +x "$work/compiler"
for suite in conformance modules data library io selfhost semantics ir backend; do
 KELORIN_TEST_EXECUTABLE="$work/compiler" sh "$tree/tests/$suite.sh"
done
printf 'PASS: %s successful corpus compilations match the C reference byte-for-byte\n' "$(wc -l < "$work/compilations" | tr -d ' ')"
