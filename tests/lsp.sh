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

# Checked names follow the import graph, unsaved text, and UTF-16 positions.
mkdir "$work/my project"
printf 'export fn greeting(name) { return name; }\n' > "$work/my project/lib.kn"
python3 - "$compiler" "$work/my project" <<'PY'
import json
import pathlib
import subprocess
import sys

compiler, folder = sys.argv[1], pathlib.Path(sys.argv[2]).resolve()
main = (folder / "main.kn").as_uri()
library = (folder / "lib.kn").as_uri()


def opened(uri, text):
    document = {"uri": uri, "languageId": "kelorin", "version": 1, "text": text}
    return {"jsonrpc": "2.0", "method": "textDocument/didOpen",
            "params": {"textDocument": document}}


def changed(uri, text):
    return {"jsonrpc": "2.0", "method": "textDocument/didChange",
            "params": {"textDocument": {"uri": uri, "version": 2},
                       "contentChanges": [{"text": text}]}}


def published(messages):
    opening = [{"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}},
               {"jsonrpc": "2.0", "method": "initialized", "params": {}}]
    closing = [{"jsonrpc": "2.0", "id": 9, "method": "shutdown"},
               {"jsonrpc": "2.0", "method": "exit"}]
    payload = b""
    for message in opening + messages + closing:
        body = json.dumps(message, ensure_ascii=False).encode()
        payload += b"Content-Length: %d\r\n\r\n" % len(body) + body
    result = subprocess.run([compiler, "lsp"], input=payload, capture_output=True, check=True)
    assert not result.stderr, result.stderr
    found, rest = [], result.stdout
    while rest:
        header, rest = rest.split(b"\r\n\r\n", 1)
        size = int(header.split(b":")[1])
        message, rest = json.loads(rest[:size]), rest[size:]
        if message.get("method") == "textDocument/publishDiagnostics":
            found.append(message["params"])
    return found


def summary(report):
    return [(item["severity"], item["code"],
             item["range"]["start"]["line"], item["range"]["start"]["character"],
             item["range"]["end"]["line"], item["range"]["end"]["character"])
            for item in report["diagnostics"]]


source = ('import "lib.kn" as lib;\n'
          'fn main() {\n'
          '    let idle = 1;\n'
          '    print("é😀" + typo);\n'
          '    lib.greeting();\n'
          '    lib.farewell("x");\n'
          '    return;\n'
          '    print(1);\n'
          '}\n')
expected = [(2, "unused_binding", 2, 8, 2, 12), (1, "unresolved_name", 3, 18, 3, 22),
            (1, "arity", 4, 4, 4, 16), (1, "missing_export", 5, 8, 5, 16),
            (2, "unreachable_code", 7, 4, 7, 13)]
reports = published([opened(main, source)])
assert summary(reports[0]) == expected, reports
print("PASS: lsp checked names, severities, and positions")

# The open library defines `farewell` although the saved file does not.
edited = "export fn greeting() { }\nexport fn farewell(name) { return name; }\n"
fixed = 'import "lib.kn" as lib;\nlib.greeting(); lib.farewell("x");\n'
reports = published([opened(library, edited), opened(main, fixed), changed(main, fixed + "typo;")])
assert [summary(item) for item in reports] == [[], [], [(1, "unresolved_name", 2, 0, 2, 4)]], reports
print("PASS: lsp unsaved modules and corrections")

# A broken import is reported in the document that needs it.
reports = published([opened(library, "fn ("), opened(main, fixed)])
assert "lib.kn:1:4" in reports[1]["diagnostics"][0]["message"], reports
print("PASS: lsp broken import")
PY
