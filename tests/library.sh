#!/bin/sh
# ==========================================================================
# KELORIN / Library
#
# File     : tests/library.sh
# Purpose  : Verify public algorithms and callback mutation behavior in
#            genuine .kn modules.
# Scope    : Independent, general-purpose Kelorin development.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
cp "$root/library/collections.kn" "$root/library/text.kn" "$root/library/results.kn" "$root/library/files.kn" "$work/"
printf 'first\nsecond\n' > "$work/lines.txt"
printf '\000\377' > "$work/bad.dat"
cat > "$work/main.kn" <<'KN'
import "collections.kn" as collections;
import "text.kn" as text;
import "results.kn" as results;
import "files.kn" as files;
fn twice(value) { return value * 2; }
fn even(value) { return value % 2 == 0; }
fn sum(total, value) { return total + value; }
let source = [1, 2, 3, 4];
let copied = collections.copy_values(source);
assert(copied != source);
list_set(copied, 0, 99);
assert(source[0] == 1);
let doubled = collections.map_values(source, twice);
assert(doubled[0] == 2 && doubled[3] == 8);
let filtered = collections.filter_values(source, even);
assert(length(filtered) == 2 && filtered[0] == 2 && filtered[1] == 4);
assert(collections.fold_values(source, 0, sum) == 10);
assert(collections.fold_values([], 42, sum) == 42);
assert(length(collections.map_values([], twice)) == 0);
assert(length(collections.filter_values([], even)) == 0);
let nested = [[1]];
let shallow = collections.copy_values(nested);
assert(nested[0] == shallow[0]);
fn mutate(value) { list_append(source, 9); return value; }
let stable = collections.map_values(source, mutate);
assert(length(stable) == 4 && length(source) == 8);
assert(stable[3] == 4);
assert(text.starts_with("世界", "世"));
assert(text.ends_with("世界😀", "😀"));
assert(text.starts_with("", ""));
assert(text.ends_with("a", ""));
assert(!text.starts_with("a", "ab"));
assert(!text.ends_with("a", "ab"));
assert(!text.starts_with("é", "é"));
let parts = text.split_nonempty("::a::::b::", "::");
assert(length(parts) == 2 && parts[0] == "a" && parts[1] == "b");
assert(length(text.split_nonempty("", ",")) == 0);
fn plus_one(value) { return value + 1; }
fn succeed(value) { return result_ok(value + 1); }
fn unexpected(value) { assert(false); return value; }
let failure = result_error("expected", "A recoverable error.");
assert(result_value(results.map_result(result_ok(2), plus_one)) == 3);
assert(results.map_result(failure, unexpected) == failure);
assert(result_value(results.and_then(result_ok(2), succeed)) == 3);
assert(results.and_then(failure, unexpected) == failure);
assert(results.unwrap_or(result_ok(2), 99) == 2);
assert(results.unwrap_or(failure, 99) == 99);
let lines = files.read_lines("lines.txt");
assert(result_is_ok(lines));
assert(length(result_value(lines)) == 3);
assert(result_value(lines)[2] == "");
assert(result_is_ok(files.write_lines("output.txt", ["alpha", "beta"])));
assert(result_value(file_read_text("output.txt")) == "alpha\nbeta");
assert(result_code(files.write_lines("lines.txt", ["replace"])) == "already_exists");
assert(result_is_ok(files.copy_file("bad.dat", "copied.dat")));
assert(result_value(file_read_bytes("copied.dat")) == bytes([0,255]));
assert(result_code(files.copy_file("missing.dat", "never.dat")) == "not_found");
assert(result_code(file_read_bytes("never.dat")) == "not_found");
assert(result_value(files.read_text_or("missing.txt", "fallback")) == "fallback");
assert(result_code(files.read_text_or("bad.dat", "fallback")) == "invalid_utf8");
assert(result_value(files.read_text_or("output.txt", "fallback")) == "alpha\nbeta");
print("Library contracts passed");
KN
(cd "$work" && "$compiler" run "$work/main.kn") > "$work/source-output"
"$compiler" compile "$work/main.kn" -o "$work/library.kbc"
rm "$work/output.txt" "$work/copied.dat"
(cd "$work" && "$compiler" execute "$work/library.kbc") > "$work/bytecode-output"
cmp "$work/source-output" "$work/bytecode-output"
grep -Fx 'Library contracts passed' "$work/source-output" > /dev/null
# Input and callback failures must agree between direct and saved execution.
for scenario in wrong_list wrong_predicate wrong_chain; do
    if [ "$scenario" = wrong_list ]; then
        printf '%s\n' 'import "collections.kn" as c;c.copy_values(1);' > "$work/reject.kn"
        expected='assertion failed'
    elif [ "$scenario" = wrong_chain ]; then
        printf '%s\n' 'import "results.kn" as r;fn f(value){return value;}r.and_then(result_ok(1),f);' > "$work/reject.kn"
        expected='assertion failed'
    else
        printf '%s\n' 'import "collections.kn" as c;fn p(value){return 1;}c.filter_values([1],p);' > "$work/reject.kn"
        expected='condition must be a boolean'
    fi
    if "$compiler" run "$work/reject.kn" > "$work/out" 2> "$work/error"; then exit 1; fi
    grep -F "$expected" "$work/error" > /dev/null
    "$compiler" compile "$work/reject.kn" -o "$work/$scenario.kbc"
    if "$compiler" execute "$work/$scenario.kbc" > "$work/out" 2> "$work/bytecode-error"; then exit 1; fi
    cmp "$work/error" "$work/bytecode-error"
done
printf 'PASS: 14 source-library functions; transformations, snapshots, Unicode, and source/bytecode parity\n'
