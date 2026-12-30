#!/bin/sh
# ==========================================================================
# KELORIN / Name and call checking
#
# File     : tests/check.sh
# Purpose  : Require exact findings, and silence wherever a program could work.
# Contract : Both compilers report the same text; warnings keep status zero;
#            programs that ran before still run.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
work=$(CDPATH= cd -- "$work" && pwd -P)
count=0
passed() { count=$((count + 1)); printf 'PASS: check %s\n' "$1"; }

# Print findings as `file:line:column-line:column severity code message`.
cat > "$work/findings.py" <<'PY'
import json
import os
import sys

text = sys.stdin.read()
if text:
    report = json.loads(text)
    for item in report.get("related", [report]):
        print("%s:%s:%s-%s:%s %s %s %s" % (
            os.path.basename(item["path"]), item["line"], item["column"],
            item["end_line"], item["end_column"],
            item["severity"], item["code"], item["message"]))
PY

inspect() {
    status=0
    "$compiler" "$@" --diagnostic-format=json > /dev/null 2> "$work/json" || status=$?
    python3 "$work/findings.py" < "$work/json" > "$work/actual"
}

# reports NAME STATUS SOURCE FINDINGS
reports() {
    printf '%b\n' "$3" > "$work/main.kn"
    if [ -n "$4" ]; then printf '%b\n' "$4" > "$work/expected"; else : > "$work/expected"; fi
    inspect check "$work/main.kn"
    diff -u "$work/expected" "$work/actual"
    test "$status" -eq "$2"
    inspect --compiler=kelorin check "$work/main.kn"
    diff -u "$work/expected" "$work/actual"
    test "$status" -eq "$2"
    passed "$1"
}

# The program must run to its end, so no error may be reported.
silent() {
    printf '%b\n' "$2" > "$work/main.kn"
    "$compiler" run "$work/main.kn" > "$work/output"
    inspect check "$work/main.kn"
    if grep ' error ' "$work/actual"; then
        printf 'False error in %s\n' "$1" >&2
        exit 1
    fi
    test "$status" -eq 0
    passed "$1"
}

# --- Undefined names --------------------------------------------------------

reports undefined 1 'fn main() {\n    let count = 1;\n    print(cuont + count);\n}' \
    "main.kn:3:11-3:16 error unresolved_name undefined name 'cuont'; did you mean 'count'?"
reports undefined_builtin 1 'pritn(1);' \
    "main.kn:1:1-1:6 error unresolved_name undefined name 'pritn'; did you mean 'print'?"
reports undefined_far 1 'fn main() { return elsewhere; }' \
    "main.kn:1:20-1:29 error unresolved_name undefined name 'elsewhere'"
reports undefined_write 1 'fn main() { total = 1; }' \
    "main.kn:1:13-1:18 error unresolved_name undefined name 'total'"
reports before_declaration 1 'fn main() {\n    print(x);\n    let x = 1;\n}' \
    "main.kn:2:11-2:12 error unresolved_name undefined name 'x': its declaration on line 3 has not run"
reports closed_scope 1 'fn main() { { let inside = 1; print(inside); } print(inside); }' \
    "main.kn:1:54-1:60 error unresolved_name undefined name 'inside'"
reports loop_scope 1 'fn main() { for (var i = 0; i < 1; i = i + 1) { } print(i); }' \
    "main.kn:1:57-1:58 error unresolved_name undefined name 'i'"
reports every_finding 1 'fn main() {\n    print(one);\n    print("é", two);\n}' \
    "main.kn:2:11-2:14 error unresolved_name undefined name 'one'
main.kn:3:5-3:10 error arity 'print' expects 1 argument, got 2
main.kn:3:17-3:20 error unresolved_name undefined name 'two'"

silent mutual_recursion 'fn even(n) { if (n == 0) { return true; } return odd(n - 1); }\nfn odd(n) { if (n == 0) { return false; } return even(n - 1); }\nprint(even(4));'
silent late_binding 'fn main() { fn get() { return later; } let later = 7; print(get()); }'
silent late_global 'fn get() { return later; } var later = 1; print(get());'
silent late_shadow 'let x = 1; fn main() { fn get() { return x; } print(get()); let x = "text"; print(get()); }'
silent conditional 'fn main() { if (true) let x = 1; print(x); }'
silent earlier_iteration 'fn main() { for (var i = 0; i < 2; i = i + 1) if (i == 1) print(kept); else let kept = 5; }'
silent for_scopes 'fn main() { let i = 9; for (var i = 0; i < 2; i = i + 1) { let i = 5; print(i); } print(i); }'
silent short_circuit 'fn main() { var on = false; on = true || on; print(on); }'
silent unused_argument 'fn pick(p) { return p; } print(pick(3));'

# --- Immutable bindings -----------------------------------------------------

reports immutable 1 'fn main() {\n    let n = 1;\n    n = 2;\n    print(n);\n}' \
    "main.kn:3:5-3:6 error immutable_write cannot assign to immutable binding 'n' (declared on line 2)"
reports immutable_parameter 1 'fn f(p) { p = 1; }' \
    "main.kn:1:11-1:12 error immutable_write cannot assign to immutable binding 'p' (parameter)"
reports immutable_builtin 1 'fn main() { print = 1; }' \
    "main.kn:1:13-1:18 error immutable_write cannot assign to immutable binding 'print' (built-in function)"
silent shadowed_mutable 'let n = 1; fn main() { var n = 2; n = 3; print(n); }'
silent conditional_mutable 'var n = 1; fn main() { if (false) let n = 2; n = 3; print(n); }'
silent late_mutable 'let n = 1; fn main() { fn set() { n = 3; } var n = 2; set(); print(n); }'

# --- Modules ----------------------------------------------------------------

printf 'import "deep.kn" as deep;\nexport let inner = deep;\nexport var live = 1;\nexport fn greeting(name) { return name; }\nfn hidden() { return live; }\nexport let alias = greeting;\nexport fn change() { live = hidden; }\n' > "$work/lib.kn"
printf 'export fn depth(a, b) { return a + b; }\n' > "$work/deep.kn"
reports missing_member 1 'import "lib.kn" as lib;\nprint(lib.greting("x"));' \
    "main.kn:2:11-2:18 error missing_export 'lib.kn' has no exported member 'greting'; did you mean 'greeting'?"
reports private_member 1 'import "lib.kn" as lib;\nfn main() { lib.hidden(); }' \
    "main.kn:2:17-2:23 error missing_export 'hidden' is not exported by 'lib.kn'"
reports builtin_member 1 'import "lib.kn" as lib;\nlib.length;' \
    "main.kn:2:5-2:11 error missing_export 'lib.kn' has no exported member 'length'"
reports reexport 1 'import "lib.kn" as lib;\nlib.inner.absent;\nlib.inner.depth(1);\nlib.alias();' \
    "main.kn:2:11-2:17 error missing_export 'deep.kn' has no exported member 'absent'
main.kn:3:1-3:16 error arity 'depth' expects 2 arguments, got 1
main.kn:4:1-4:10 error arity 'alias' expects 1 argument, got 0"
silent reexport_valid 'import "lib.kn" as lib;\nprint(lib.inner.depth(1, 2)); print(lib.alias("x"));'
silent live_member 'import "lib.kn" as lib;\nlib.change(); print(lib.live());'
silent module_value 'import "lib.kn" as lib;\nimport "deep.kn" as deep;\nfn use(m) { return type_of(m); } var m = lib; m = deep; print(m.depth(1, 2)); print(use(lib));'
silent shadowed_alias 'import "lib.kn" as lib;\nfn main() { let lib = {"k": 1}; print(lib["k"]); }'

printf 'fn broken() { return typo; }\nexport let ok = 1;\n' > "$work/faulty.kn"
reports imported_error 1 'import "faulty.kn" as faulty;\nprint(faulty.ok);\nprint(tpyo);' \
    "main.kn:3:7-3:11 error unresolved_name undefined name 'tpyo'
faulty.kn:1:22-1:26 error unresolved_name undefined name 'typo'"

# A cycle is still one compile-time error, not a list of findings.
printf 'import "cycle-b.kn" as b;\nexport let one = b;\n' > "$work/cycle-a.kn"
printf 'import "cycle-a.kn" as a;\nexport let two = a.one;\n' > "$work/cycle-b.kn"
printf 'import "cycle-a.kn" as a;\nprint(a.one);\n' > "$work/main.kn"
for selected in "" --compiler=kelorin; do
    # shellcheck disable=SC2086
    inspect $selected check "$work/main.kn"
    test "$status" -eq 1
    test "$(wc -l < "$work/actual")" -eq 1
    grep -iE 'cyclic (module )?import' "$work/actual" > /dev/null
done
passed cyclic_import

# --- Calls ------------------------------------------------------------------

reports arity 1 'fn add(a, b) { return a + b; }\nfn main() { add(1); }' \
    "main.kn:2:13-2:16 error arity 'add' expects 2 arguments, got 1"
reports arity_alias 1 'fn add(a, b) { return a + b; }\nlet plus = add;\nplus(1, 2, 3);' \
    "main.kn:3:1-3:5 error arity 'plus' expects 2 arguments, got 3"
silent arity_mutable 'fn one(a) { return a; } fn two(a, b) { return a + b; } var f = one; f = two; print(f(1, 2));'
silent arity_parameter 'fn two(a, b) { return a + b; } fn call(print) { return print(1, 2); } print(call(two));'
silent arity_shadow 'fn main() { fn length(a, b) { return a + b; } print(length(1, 2)); }'
silent arity_conditional 'fn main() { if (true) fn f() { return 1; } else fn f(a) { return a; } print(f()); }'
silent arity_late 'fn f(a) { return a; } fn main() { fn call() { return f(); } fn f() { return 2; } print(call()); print(1); }'

# --- Duplicate declarations -------------------------------------------------

reports duplicate 1 'fn main() {\n    let a = 1;\n    var a = 2;\n    print(a);\n}' \
    "main.kn:3:9-3:10 error duplicate_binding 'a' is already defined in this scope (declared on line 2)"
reports duplicate_builtin 1 'fn print(x) { return x; }' \
    "main.kn:1:4-1:9 error duplicate_binding 'print' is already defined in this scope (built-in function)"
reports duplicate_parameter 1 'fn f(a) { let a = 1; return a; }' \
    "main.kn:1:15-1:16 error duplicate_binding 'a' is already defined in this scope (parameter)"
silent duplicate_branches 'fn main() { if (true) let a = 1; else let a = 2; print(a); }'
silent duplicate_maybe 'fn main() { if (false) let a = 1; let a = 2; print(a); }'
silent duplicate_iterations 'fn main() { for (var i = 0; i < 3; i = i + 1) { let a = i; print(a); } }'

# --- Warnings ---------------------------------------------------------------

reports unused 0 'import "deep.kn" as deep;\nfn main() {\n    let idle = 1;\n    var stored = 1;\n    stored = 2;\n    fn helper() { }\n}' \
    "main.kn:1:21-1:25 warning unused_import import 'deep' is never used
main.kn:3:9-3:13 warning unused_binding 'idle' is never used
main.kn:4:9-4:15 warning unused_binding 'stored' is assigned but never read
main.kn:6:8-6:14 warning unused_binding 'helper' is never used"
reports unused_exempt 0 'import "deep.kn" as _deep;\nlet global = 1;\nfn main(argument) { let _idle = 1; fn _helper() { } }' ''
reports unreachable 0 'fn main() {\n    for (;;) { break; print(1); }\n    while (true) { continue; }\n    return 1;\n    print(2);\n    print("é");\n}' \
    "main.kn:2:23-2:32 warning unreachable_code unreachable code
main.kn:5:5-6:17 warning unreachable_code unreachable code"
reports unreachable_branches 0 'fn f(x) { if (x) { return 1; } else { return 2; } print(x); }' \
    "main.kn:1:51-1:60 warning unreachable_code unreachable code"
reports reachable_empty 0 'fn f(x) { if (x) { return 1; } return 2;; }' ''
reports dead_names 1 'fn main() {\n    return;\n    let known = 1;\n    print(known + unknown);\n}' \
    "main.kn:3:5-4:28 warning unreachable_code unreachable code
main.kn:4:19-4:26 error unresolved_name undefined name 'unknown'; did you mean 'known'?"

# --- Output and limits ------------------------------------------------------

printf 'fn main() {\n    let idle = 1;\n    print(typo);\n}\n' > "$work/main.kn"
if "$compiler" check "$work/main.kn" 2> "$work/actual"; then exit 1; fi
printf "%s:2:9: warning: 'idle' is never used\n%s:3:11: error: undefined name 'typo'\n" \
    "$work/main.kn" "$work/main.kn" > "$work/expected"
diff -u "$work/expected" "$work/actual"
passed text_output

{
    printf 'fn main() {\n'
    i=0
    while [ "$i" -lt 120 ]; do printf '    let idle%s = 1;\n' "$i"; i=$((i + 1)); done
    printf '    print(typo);\n}\n'
} > "$work/main.kn"
inspect check "$work/main.kn"
test "$status" -eq 1
test "$(wc -l < "$work/actual")" -eq 101
grep "error unresolved_name" "$work/actual" > /dev/null
grep "warning finding_limit 21 more findings in this file are not shown" "$work/actual" > /dev/null
passed bounded_findings

# --- Other commands ---------------------------------------------------------

printf 'fn unused() { return typo; }\nfn main() { if (false) { typo(); } return; typo(); }\n' > "$work/main.kn"
"$compiler" run "$work/main.kn" 2> "$work/error"
"$compiler" compile "$work/main.kn" -o "$work/main.kbc" 2>> "$work/error"
"$compiler" execute "$work/main.kbc" 2>> "$work/error"
test ! -s "$work/error"
passed run_unchanged

"$compiler" init "$work/project" > /dev/null
printf 'export fn shared() { return typo; }\n' > "$work/project/common.kn"
printf 'import "common.kn" as common;\nfn main() { print(common.shred()); }\n' > "$work/project/main.kn"
printf 'import "common.kn" as common;\nfn main() { let idle = 1; common.shared(); }\n' > "$work/project/tests.kn"
for selected in "" --compiler=kelorin; do
    # shellcheck disable=SC2086
    inspect $selected project check "$work/project"
    test "$status" -eq 1
    cat > "$work/expected" <<'EOF'
main.kn:2:26-2:31 error missing_export 'common.kn' has no exported member 'shred'; did you mean 'shared'?
common.kn:1:29-1:33 error unresolved_name undefined name 'typo'
tests.kn:2:17-2:21 warning unused_binding 'idle' is never used
EOF
    diff -u "$work/expected" "$work/actual"
done
passed project_check

# Native output accepts a call to a function declared later, so only warnings
# may be added to what the native compiler reports.
printf 'let a = f();\nfn f() { return 1; }\nfn main() { let idle = 1; print(a); }\n' > "$work/main.kn"
inspect native check "$work/main.kn" --target=x86_64-linux
test "$status" -eq 0
printf "main.kn:3:17-3:21 warning unused_binding 'idle' is never used\n" > "$work/expected"
diff -u "$work/expected" "$work/actual"
passed native_check

# Files that import modules outside their own directory are excerpts.
for source in "$root"/compiler/selfhost/*.kn "$root"/compiler/native/*.kn \
    "$root"/compiler/rust/templates/*.kn "$root"/library/*.kn "$root"/benchmarks/*.kn \
    "$root"/examples/*.kn "$root"/examples/*/*.kn "$root"/examples/*/*/*.kn \
    "$root"/integrations/registry/samples/collections.kn; do
    inspect check "$source"
    if [ "$status" -ne 0 ]; then cat "$work/actual" >&2; exit 1; fi
    case "$source" in
        "$root"/library/*|"$root"/examples/*) test ! -s "$work/actual" || { cat "$work/actual" >&2; exit 1; } ;;
    esac
done
passed repository_sources
printf 'Name and call checking passed (%s checks).\n' "$count"
