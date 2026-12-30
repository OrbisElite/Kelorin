#!/bin/sh
# ==========================================================================
# KELORIN / Native acceptance
#
# File     : tests/native.sh
# Purpose  : Compare native programs with the VM and verify failure boundaries.
# Contract : Isolated outputs; no replacement of developer files.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native %s\n' "$1"; }
reject() {
    expected=$1
    shift
    if "$@" > "$work/out" 2> "$work/err"; then
        printf 'Unexpected success\n' >&2; exit 1
    fi
    grep -F "$expected" "$work/err" > /dev/null || { cat "$work/err" >&2; exit 1; }
    passed "$expected"
}

# Assembly emission is portable even when the host cannot execute this target.

for target in x86_64-linux x86_64-macos; do
    "$compiler" native emit "$root/examples/native/main.kn" "--target=$target" -o "$work/$target.s" > /dev/null
    "$compiler" native emit "$root/examples/native/main.kn" "--target=$target" -o "$work/$target-again.s" > /dev/null
    cmp "$work/$target.s" "$work/$target-again.s"
    passed "$target deterministic assembly"
done
reject 'unsupported native target' "$compiler" native emit "$root/examples/native/main.kn" --target=unknown -o "$work/invalid.s"
test ! -e "$work/invalid.s"

# Rejection cannot run input or create a partial public output.

invalid() {
    printf '%s\n' "$1" > "$work/rejected.kn"
    reject "$2" "$compiler" native emit "$work/rejected.kn" --target=x86_64-linux -o "$work/rejected.s"
    test ! -e "$work/rejected.s"
}
invalid 'print("not executed"); fn main() {}' 'only function declarations'
invalid 'fn main() { list_set([], true, 1); }' 'integer operands'
invalid 'fn main() { let a; }' 'require an initializer'
invalid 'fn main() { let a = 1; a = 2; }' 'immutable binding'
invalid 'fn main() { var a = 1; a = true; }' 'integer operands'
invalid 'fn main() { print(missing); }' 'initialized binding'
invalid 'fn main() { if (1) {} }' 'boolean operands'
invalid 'fn main() { if (true) var a = 1; }' 'require braces'
invalid 'fn main() { fn nested() {} }' 'outside native profile 3'
invalid 'fn f() { let x = 1; let x = 2; } fn main() {}' 'unique in their scope'
invalid 'fn main() { print(unknown()); }' 'function is unavailable'
invalid 'fn f(x) { return x; } fn main() { f(); }' 'argument count'
invalid 'fn f(x) { return x; } fn main() { let f = 1; f(true); }' 'function is unavailable'
invalid 'fn main(x) {}' 'supported signature'
invalid 'fn main() {} fn main() {}' 'unique, unexported'
invalid 'fn main() { var print = 1; }' 'cannot shadow functions'
invalid 'import "absent.kn" as dependency; fn main() {}' 'cannot resolve import'
invalid 'fn main() { print(1 == true); }' 'matching scalar types'
invalid 'fn main() { print(9223372036854775808); }' 'integer_range'
invalid 'fn helper() { return 1; }' 'requires fn main'

printf 'preserve\n' > "$work/preserved.s"
reject 'output already exists' "$compiler" native emit "$root/examples/native/main.kn" --target=x86_64-linux -o "$work/preserved.s"
test "$(cat "$work/preserved.s")" = preserve
ln -s "$work/preserved.s" "$work/alias.s"
reject 'output already exists' "$compiler" native emit "$root/examples/native/main.kn" --target=x86_64-linux -o "$work/alias.s"
test "$(cat "$work/preserved.s")" = preserve

case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native execution requires an x86-64 target host; emission and rejection passed.\n'; exit 0 ;;
esac

compare() {
    source=$1
    "$compiler" native build "$source" -o "$work/program-$count" > /dev/null
    "$work/program-$count" > "$work/native.out"
    "$compiler" run "$source" > "$work/vm.out"
    cmp "$work/native.out" "$work/vm.out"
    passed "execution parity $count"
}
compare "$root/examples/native/main.kn"
cat > "$work/scalars.kn" <<'SOURCE'
fn combine(a, b, c) { return a * 100 + b * 10 + c; }
fn choose(n) { if (n < 0) { return -n; } else { return n; } }
fn main() {
    print(0); print(010); print(00009); print(-0);
    print(-9223372036854775808); print(9223372036854775807);
    print(9223372036854775807 / 10); print(-17 / 3); print(-17 % 3);
    print(17 / -3); print(17 % -3); print(-17 / -3); print(-17 % -3);
    print(2 + combine(1, combine(0, 0, 2), 3) * 4);
    print(choose(-6)); print(choose(9));
    var a = 0; print(combine(a = a + 1, a = a + 1, a = a + 1));
    var flag = false; print(false && (flag = true)); assert(!flag);
    print(true || (flag = true)); assert(!flag);
    print(!false); print(1 < 2); print(1 <= 1); print(2 > 1); print(2 >= 2);
    print(1 == 1); print(1 != 1); print(true == false); print(true != false);
    print(false || true); print(true && false);
    var total = 0; var i = 0;
    while (i < 5) { let extra = i * 2; total = total + extra; i = i + 1; }
    { let total = 99; print(total); }
    print(total); print("quotes: \" slash: \\ newline:\n世界");
    return;
}
SOURCE
compare "$work/scalars.kn"

# Numeric edge operations must agree on failure rather than wrap or trap.

failure() {
    printf '%s\n' "$1" > "$work/failure.kn"
    "$compiler" native build "$work/failure.kn" -o "$work/fail-$count" > /dev/null
    reject "$2" "$work/fail-$count"
    reject "$2" "$compiler" run "$work/failure.kn"
}
failure 'fn main() { print(9223372036854775807 + 1); }' 'integer overflow'
failure 'fn main() { print(-9223372036854775808 - 1); }' 'integer overflow'
failure 'fn main() { print(9223372036854775807 * 2); }' 'integer overflow'
failure 'fn main() { print(-(-9223372036854775808)); }' 'integer overflow'
failure 'fn main() { print(-9223372036854775808 / -1); }' 'integer overflow'
failure 'fn main() { print(-9223372036854775808 % -1); }' 'integer overflow'
failure 'fn main() { print(1 / 0); }' 'division by zero'
failure 'fn main() { print(1 % 0); }' 'division by zero'
failure 'fn main() { assert(false); }' 'assertion failed'
printf 'fn main() { while (true) {} }\n' > "$work/loop.kn"
"$compiler" native build "$work/loop.kn" -o "$work/loop" > /dev/null
KELORIN_STEP_LIMIT=1000000; export KELORIN_STEP_LIMIT
reject 'execution limit exceeded' "$work/loop"
for invalid in 0 -1 many 99999999999999999999 ''; do
    KELORIN_STEP_LIMIT=$invalid
    reject 'must be a positive integer' "$work/loop"
done
unset KELORIN_STEP_LIMIT
printf 'fn recurse(n) { return recurse(n + 1); } fn main() { recurse(0); }\n' > "$work/recursion.kn"
"$compiler" native build "$work/recursion.kn" -o "$work/recursion" > /dev/null
reject 'call limit exceeded' "$work/recursion"

# Determinism excludes temporary directory identity.

"$compiler" native build "$root/examples/native/main.kn" -o "$work/repeat-one" > /dev/null
"$compiler" native build "$root/examples/native/main.kn" -o "$work/repeat-two" > /dev/null
cmp "$work/repeat-one" "$work/repeat-two"
passed 'byte-identical native builds'
cp "$work/repeat-one" "$work/standalone"
(cd / && "$work/standalone") > "$work/moved.out"
"$compiler" run "$root/examples/native/main.kn" > "$work/expected.out"
cmp "$work/moved.out" "$work/expected.out"
passed 'standalone executable outside source directory'
KELORIN_NATIVE_CC="$work/absent-tool"; export KELORIN_NATIVE_CC
reject 'cannot start native assembler/linker' "$compiler" native build "$root/examples/native/main.kn" -o "$work/no-output"
test ! -e "$work/no-output"
unset KELORIN_NATIVE_CC
for path in "$work"/.kelorin-native-*; do test ! -e "$path" || exit 1; done
passed 'failed build cleanup'
case "$(uname -s)" in Linux) other=x86_64-macos ;; *) other=x86_64-linux ;; esac
reject 'matching target host' "$compiler" native build "$root/examples/native/main.kn" "--target=$other" -o "$work/cross"
test ! -e "$work/cross"
printf '#!/bin/sh\nexit 1\n' > "$work/failing-tool"
chmod +x "$work/failing-tool"
KELORIN_NATIVE_CC="$work/failing-tool"; export KELORIN_NATIVE_CC
reject 'assembler/linker failed' "$compiler" native build "$root/examples/native/main.kn" -o "$work/link-failed"
test ! -e "$work/link-failed"
unset KELORIN_NATIVE_CC
reject 'output already exists' "$compiler" native build "$root/examples/native/main.kn" -o "$work/repeat-one"
cmp "$work/repeat-one" "$work/repeat-two"
mkdir "$work/existing-directory"
reject 'output already exists' "$compiler" native emit "$root/examples/native/main.kn" -o "$work/existing-directory"
ln -s "$work/missing-target" "$work/dangling"
reject 'output already exists' "$compiler" native emit "$root/examples/native/main.kn" -o "$work/dangling"
test ! -e "$work/missing-target"
mkdir "$work/path with spaces"
cp "$root/examples/native/main.kn" "$work/path with spaces/input.kn"
"$compiler" native build "$work/path with spaces/input.kn" -o "$work/path with spaces/output" > /dev/null
"$work/path with spaces/output" > "$work/spaces.out"
cmp "$work/spaces.out" "$work/expected.out"
passed 'paths with spaces'

# Fixed profile limits are checked at both acceptance and rejection edges.

printf 'fn main() {\n' > "$work/locals.kn"
i=0
while [ "$i" -lt 128 ]; do
    printf 'let value%s = %s;\n' "$i" "$i" >> "$work/locals.kn"
    i=$((i + 1))
done
printf 'print(value127); }\n' >> "$work/locals.kn"
compare "$work/locals.kn"
sed 's/print(value127);/let extra = 1; print(value127);/' "$work/locals.kn" > "$work/too-many.kn"
reject '128 local slots' "$compiler" native emit "$work/too-many.kn" -o "$work/too-many.s"
test ! -e "$work/too-many.s"
printf 'fn main() {}\n' > "$work/functions.kn"
i=0
while [ "$i" -lt 383 ]; do
    printf 'fn f%s() { return %s; }\n' "$i" "$i" >> "$work/functions.kn"
    i=$((i + 1))
done
compare "$work/functions.kn"
grep -v '^fn main' "$work/functions.kn" > "$work/part-one.kn"
cp "$work/part-one.kn" "$work/part-two.kn"
printf 'import "part-one.kn" as one;\nimport "part-two.kn" as two;\n' >> "$work/functions.kn"
reject '1024 functions' "$compiler" native emit "$work/functions.kn" -o "$work/functions.s"
test ! -e "$work/functions.s"
cat > "$work/arguments.kn" <<'SOURCE'
fn sum(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p) {
    print(a + p);
    return a+b+c+d+e+f+g+h+i+j+k+l+m+n+o+p;
}
fn main() { print(7 + sum(1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16)); }
SOURCE
compare "$work/arguments.kn"
invalid 'fn f(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q) { return a; } fn main() {}' 'supported signature'
invalid 'fn f(a) { a = 1; return a; } fn main() {}' 'immutable binding'
invalid 'fn main() { { let secret = 1; } print(secret); }' 'initialized binding'
invalid 'fn main() { let n = 1; let n = 2; }' 'unique in their scope'
"$compiler" native emit "$work/path with spaces/input.kn" -o "$work/relocated.s" > /dev/null
case "$(uname -s)" in Linux) this_target=x86_64-linux ;; *) this_target=x86_64-macos ;; esac
cmp "$work/relocated.s" "$work/$this_target.s"
cmp "$work/path with spaces/output" "$work/repeat-one"
passed 'relocated source reproducibility'
printf 'PASS: %s native acceptance checks\n' "$count"
