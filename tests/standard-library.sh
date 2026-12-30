#!/bin/sh
# ==========================================================================
# KELORIN / Standard library acceptance
#
# File     : tests/standard-library.sh
# Purpose  : Run every library module through both bytecode compilers and
#            native output, including HTTP exchanges over loopback.
# Contract : Programs stop with an error status when any check fails. The
#            Kelorin compiler runs in its expanded profile through build.kn.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
data="$root/tests/data/standard-library"
work=$(mktemp -d)
servers=
trap 'for id in $servers; do kill "$id" 2>/dev/null || :; done; rm -r "$work"' EXIT HUP INT TERM
programs="vectors contracts formats json collections text data time task"
reference="$root/docs/standard-library.md"
paths="bootstrap kelorin"
case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) paths="$paths native" ;;
    *) printf 'SKIP: native comparisons require an x86-64 target host.\n' ;;
esac
cd "$data"

for module in "$root"/library/*.kn "$data"/*.kn; do "$compiler" format "$module" --check; done
printf 'PASS: standard library formatting\n'

# Arguments: execution path, source file, and output file.
build() {
    case "$1" in
        bootstrap) "$compiler" compile "$2" -o "$3" > /dev/null ;;
        kelorin) "$compiler" run build.kn -- "$2" > "$3" ;;
        native) "$compiler" native build "$2" -o "$3" > /dev/null ;;
    esac
}

start() {
    path=$1
    program=$2
    shift 2
    if [ "$path" = native ]; then exec "$work/$program-$path" "$@"; fi
    exec "$compiler" execute "$work/$program-$path" -- "$@"
}

# Take each example and its expected output from the reference.
mkdir "$work/doc"
cp -R "$root/library" "$work/doc/library"
awk -v folder="$work/doc" '
    /^```kn$/ { count++; file = folder "/example" count ".kn"; next }
    /^```text$/ { file = folder "/example" count ".txt"; next }
    /^```$/ { file = ""; next }
    file != "" { print > file }
' "$reference"
examples=$(cd "$work/doc" && ls example*.kn | sed 's/\.kn$//')
test "$(printf '%s\n' "$examples" | wc -l)" -eq 11

for path in $paths; do
    for program in $programs failing http; do build "$path" "$data/$program.kn" "$work/$program-$path"; done
    for program in $programs; do
        (start "$path" "$program" ./) > "$work/output"
        printf '%s: %s\n' "$(cat "$work/output")" "$path"
    done
    if (start "$path" failing) > "$work/output" 2> "$work/error"; then exit 1; fi
    test ! -s "$work/output"
    grep "^FAIL" "$work/error" | cmp - failing-output.txt
    printf "PASS: failed checks stop the program: %s\n" "$path"
    for example in $examples; do
        "$compiler" format "$work/doc/$example.kn" --check
        build "$path" "$work/doc/$example.kn" "$work/$example-$path"
        (start "$path" "$example") | cmp - "$work/doc/$example.txt"
    done
    printf 'PASS: documented examples: %s\n' "$path"
    for example in orders report service; do
        build "$path" "$root/examples/library/$example.kn" "$work/$example-$path"
    done
    (start "$path" orders "$root/examples/library/orders.json") | cmp - orders-output.txt
    (start "$path" report "$root/examples/library/sales.csv") | cmp - report-output.txt
    printf 'PASS: example programs: %s\n' "$path"
done

# Each server answers a client from the next path, so the paths also interoperate.
port=$((42000 + $$ % 2000 * 2))
for path in $paths; do
    case "$path" in
        bootstrap) client=kelorin ;;
        kelorin) client=${paths##* } ;;
        *) client=bootstrap ;;
    esac
    (start "$path" http serve "$port" "$((port + 1))") & first=$!
    (start "$path" http canned "$port" "$((port + 1))") & second=$!
    servers="$first $second"
    (start "$client" http client "$port" "$((port + 1))") > "$work/output"
    wait "$first"
    wait "$second"
    servers=
    printf '%s: %s server, %s client\n' "$(cat "$work/output")" "$path" "$client"
    port=$((port + 2))
done
printf 'Standard library acceptance passed.\n'
