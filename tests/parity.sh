#!/bin/sh
# ==========================================================================
# KELORIN / Compiler path comparison
#
# File     : tests/parity.sh
# Purpose  : Run one program through both bytecode compilers and native output.
# Contract : Sourced by language suites; every accepted path prints equal text.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
native=true
case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) native=false; printf 'SKIP: native comparisons require an x86-64 target host.\n' ;;
esac

accept() {
    count=$((count + 1))
    printf '%s\n' "$2" > "$work/$1.kn"
    printf '%b\n' "$3" > "$work/expected"
    "$compiler" run "$work/$1.kn" > "$work/actual"
    diff -u "$work/expected" "$work/actual"
    "$compiler" --compiler=kelorin run "$work/$1.kn" > "$work/actual"
    diff -u "$work/expected" "$work/actual"
    if "$native"; then
        "$compiler" native build "$work/$1.kn" -o "$work/$1" > /dev/null
        "$work/$1" > "$work/actual"
        diff -u "$work/expected" "$work/actual"
    fi
    printf 'PASS: %s %s\n' "$suite" "$1"
}

reject() {
    count=$((count + 1))
    printf '%s\n' "$2" > "$work/$1.kn"
    for selected in bootstrap kelorin; do
        set -- "$1" "$2" "$3"
        if [ "$selected" = kelorin ]; then
            "$compiler" --compiler=kelorin check "$work/$1.kn" > /dev/null 2> "$work/error" && status=0 || status=$?
        else
            "$compiler" check "$work/$1.kn" > /dev/null 2> "$work/error" && status=0 || status=$?
        fi
        if [ "$status" -eq 0 ]; then
            printf 'Unexpected success: %s (%s)\n' "$1" "$selected" >&2
            exit 1
        fi
        grep -iE "$3" "$work/error" > /dev/null || { cat "$work/error" >&2; exit 1; }
    done
    printf 'PASS: %s rejects %s\n' "$suite" "$1"
}

# A runtime failure must stop every path; bytecode paths share their message.

fails() {
    count=$((count + 1))
    printf '%s\n' "$2" > "$work/$1.kn"
    for selected in bootstrap kelorin native; do
        expected=$3
        case "$selected" in
            bootstrap) "$compiler" run "$work/$1.kn" > /dev/null 2> "$work/error" && status=0 || status=$? ;;
            kelorin) "$compiler" --compiler=kelorin run "$work/$1.kn" > /dev/null 2> "$work/error" && status=0 || status=$? ;;
            native)
                "$native" || continue
                expected=$4
                "$compiler" native build "$work/$1.kn" -o "$work/$1" > /dev/null 2> "$work/error" && status=0 || status=$?
                if [ "$status" -eq 0 ]; then
                    "$work/$1" > /dev/null 2> "$work/error" && status=0 || status=$?
                fi ;;
        esac
        if [ "$status" -eq 0 ]; then
            printf 'Unexpected success: %s (%s)\n' "$1" "$selected" >&2
            exit 1
        fi
        grep -iE "$expected" "$work/error" > /dev/null || { cat "$work/error" >&2; exit 1; }
    done
    printf 'PASS: %s fails %s\n' "$suite" "$1"
}
