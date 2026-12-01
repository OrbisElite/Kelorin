#!/bin/sh
# ==========================================================================
# KELORIN / Minimal language server
#
# File     : tests/lsp.sh
# Purpose  : Verify kelorin lsp initialize + diagnostic publish over stdio.
# Contract : Offline JSON-RPC; no network; exit after shutdown.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM

send() {
    body=$1
    printf 'Content-Length: %s\r\n\r\n%s' "${#body}" "$body"
}

# Valid multiline document must publish an empty diagnostics array.
{
    send '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}'
    send '{"jsonrpc":"2.0","method":"initialized","params":{}}'
    send '{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file://'"$work"'/ok.kn","languageId":"kelorin","version":1,"text":"fn main() {\n  print(1);\n}\n"}}}'
    send '{"jsonrpc":"2.0","id":2,"method":"shutdown","params":null}'
    send '{"jsonrpc":"2.0","method":"exit","params":null}'
} | "$compiler" lsp > "$work/ok.out" 2> "$work/ok.err"

grep -F '"name":"kelorin-lsp"' "$work/ok.out" > /dev/null
grep -F 'publishDiagnostics' "$work/ok.out" > /dev/null
grep -F '"diagnostics":[]' "$work/ok.out" > /dev/null
test ! -s "$work/ok.err"

# Broken document must publish a severity-1 diagnostic with a range.
{
    send '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}'
    send '{"jsonrpc":"2.0","method":"initialized","params":{}}'
    send '{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file://'"$work"'/broken.kn","languageId":"kelorin","version":1,"text":"fn main() { print(;\n}"}}}'
    send '{"jsonrpc":"2.0","id":2,"method":"shutdown","params":null}'
    send '{"jsonrpc":"2.0","method":"exit","params":null}'
} | "$compiler" lsp > "$work/out" 2> "$work/err"

grep -F 'publishDiagnostics' "$work/out" > /dev/null
grep -F '"severity":1' "$work/out" > /dev/null
grep -F '"range"' "$work/out" > /dev/null
test ! -s "$work/err"
printf 'PASS: lsp initialize/diagnostics/shutdown\n'
