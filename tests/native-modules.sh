#!/bin/sh
# ==========================================================================
# KELORIN / Native module acceptance
#
# File     : tests/native-modules.sh
# Purpose  : Verify native graph identity, exports, isolation, and project use.
# Contract : Failed compilation publishes nothing and never executes source.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native modules %s\n' "$1"; }
reject() {
    expected=$1
    shift
    if "$@" > "$work/out" 2> "$work/err"; then
        printf 'Unexpected native graph success\n' >&2; exit 1
    fi
    grep -F "$expected" "$work/err" > /dev/null || { cat "$work/err" >&2; exit 1; }
    passed "$expected"
}

for target in x86_64-linux x86_64-macos; do
    "$compiler" native check "$root/examples/native/modules/main.kn" "--target=$target" > /dev/null
    "$compiler" native emit "$root/examples/native/modules/main.kn" "--target=$target" -o "$work/$target.s" > /dev/null
    passed "$target graph check and emission"
done
reject 'unsupported native target' "$compiler" native check "$root/examples/native/modules/main.kn" --target=unknown

mkdir "$work/graph"
cat > "$work/graph/shared.kn" <<'SOURCE'
fn hidden(n) { return n + 2; }
export fn value(n) { return hidden(n); }
SOURCE
printf 'import "shared.kn" as shared; export fn value(n) { return shared.value(n) + 1; }\n' > "$work/graph/left.kn"
printf 'import "shared.kn" as shared; export fn value(n) { return shared.value(n) + 2; }\n' > "$work/graph/right.kn"
printf 'import "left.kn" as left; import "right.kn" as right; fn main() { print(left.value(10)); print(right.value(10)); }\n' > "$work/graph/main.kn"
"$compiler" native check "$work/graph/main.kn" --target=x86_64-linux > /dev/null
passed diamond_graph_and_isolated_names

printf 'import "shared.kn" as shared; fn main() { print(shared.hidden(1)); }\n' > "$work/graph/private.kn"
reject 'not exported' "$compiler" native emit "$work/graph/private.kn" --target=x86_64-linux -o "$work/private.s"
test ! -e "$work/private.s"
printf 'import "shared.kn" as shared; fn main() { print(shared.absent(1)); }\n' > "$work/graph/absent.kn"
reject 'not exported' "$compiler" native check "$work/graph/absent.kn" --target=x86_64-linux
printf 'import "shared.kn" as shared; fn main() { let shared = 1; }\n' > "$work/graph/shadow.kn"
reject 'cannot shadow functions' "$compiler" native check "$work/graph/shadow.kn" --target=x86_64-linux
printf 'import "shared.kn" as same; import "left.kn" as same; fn main() {}\n' > "$work/graph/duplicate.kn"
reject 'unique' "$compiler" native check "$work/graph/duplicate.kn" --target=x86_64-linux
printf 'import "shared.kn" as value; fn value() { return 1; } fn main() {}\n' > "$work/graph/collision.kn"
reject 'unique' "$compiler" native check "$work/graph/collision.kn" --target=x86_64-linux
printf 'import "shared.kn" as length; fn main() {}\n' > "$work/graph/builtin.kn"
reject 'cannot shadow builtins' "$compiler" native check "$work/graph/builtin.kn" --target=x86_64-linux
printf 'import "cycle-b.kn" as other; fn main() {}\n' > "$work/graph/cycle-a.kn"
printf 'import "cycle-a.kn" as other; export fn f() { return 1; }\n' > "$work/graph/cycle-b.kn"
reject 'Cyclic native module' "$compiler" native check "$work/graph/cycle-a.kn" --target=x86_64-linux
printf 'import "missing.kn" as other; fn main() {}\n' > "$work/graph/missing.kn.input"
reject 'cannot resolve import' "$compiler" native check "$work/graph/missing.kn.input" --target=x86_64-linux
printf 'print(1);\n' > "$work/graph/global.kn"
printf 'import "global.kn" as global; fn main() {}\n' > "$work/graph/global-entry.kn"
reject 'only function declarations' "$compiler" native check "$work/graph/global-entry.kn" --target=x86_64-linux
grep -F 'global.kn:' "$work/err" > /dev/null
passed dependency_diagnostic_path
printf 'export fn value(n) { return n; } fn main() {}\n' > "$work/graph/dependency-main.kn"
printf 'import "dependency-main.kn" as other; fn main() {}\n' > "$work/graph/main-conflict.kn"
reject 'supported signature' "$compiler" native check "$work/graph/main-conflict.kn" --target=x86_64-linux

# Repeated canonical files are deduplicated even through directory aliases.

ln -s "$work/graph/shared.kn" "$work/graph/alias.kn"
printf 'import "shared.kn" as first; import "alias.kn" as second; fn main() { print(first.value(5) + second.value(5)); }\n' > "$work/graph/aliased.kn"
"$compiler" native check "$work/graph/aliased.kn" --target=x86_64-linux > /dev/null
passed canonical_alias_deduplication

mkdir "$work/limits"
i=0
while [ "$i" -lt 32 ]; do
    next=$((i + 1))
    if [ "$i" -eq 0 ]; then
        printf 'import "module1.kn" as next; fn main() { print(next.value()); }\n' > "$work/limits/module0.kn"
    elif [ "$i" -lt 31 ]; then
        printf 'import "module%s.kn" as next; export fn value() { return next.value(); }\n' "$next" > "$work/limits/module$i.kn"
    else
        printf 'export fn value() { return 31; }\n' > "$work/limits/module$i.kn"
    fi
    i=$next
done
"$compiler" native check "$work/limits/module0.kn" --target=x86_64-linux > /dev/null
passed exact_module_capacity
printf 'import "module32.kn" as next; export fn value() { return next.value(); }\n' > "$work/limits/module31.kn"
printf 'export fn value() { return 32; }\n' > "$work/limits/module32.kn"
reject 'exceeds 32 modules' "$compiler" native check "$work/limits/module0.kn" --target=x86_64-linux

case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native execution requires a supported x86-64 host.\n'; exit 0 ;;
esac

"$compiler" native build "$work/graph/main.kn" -o "$work/diamond" > /dev/null
"$work/diamond" > "$work/native.out"
"$compiler" run "$work/graph/main.kn" > "$work/vm.out"
cmp "$work/native.out" "$work/vm.out"
passed diamond_execution_parity

"$compiler" native build "$work/graph/aliased.kn" -o "$work/aliased" > /dev/null
"$work/aliased" > "$work/native.out"
"$compiler" run "$work/graph/aliased.kn" > "$work/vm.out"
cmp "$work/native.out" "$work/vm.out"
passed aliased_execution_parity

mkdir "$work/relocated"
cp "$work/graph/main.kn" "$work/graph/left.kn" "$work/graph/right.kn" "$work/graph/shared.kn" "$work/relocated/"
"$compiler" native build "$work/relocated/main.kn" -o "$work/relocated-program" > /dev/null
cmp "$work/diamond" "$work/relocated-program"
passed relocated_module_binary_identity

mkdir "$work/project"
cp "$root/examples/native/modules/"* "$work/project/"
"$compiler" project native "$work/project" -o program > /dev/null
"$work/project/program" > "$work/native.out"
"$compiler" project run "$work/project" > "$work/vm.out"
cmp "$work/native.out" "$work/vm.out"
passed project_native_execution
reject 'output already exists' "$compiler" project native "$work/project" -o program

# Successful check cannot invoke a configured failing external tool.

KELORIN_NATIVE_CC="$work/missing-tool" "$compiler" native check "$work/project/main.kn" > /dev/null
passed check_without_external_tool

printf 'PASS: %s native module acceptance checks\n' "$count"
