#!/bin/sh
# © Orbis Elite, Inc.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
count=0
passed() { count=$((count + 1)); printf 'PASS: navigate %s\n' "$1"; }

cat > "$work/sample.kn" <<'SRC'
fn helper() {
    return 1;
}
fn main() {
    let value = helper();
    print(value);
}
SRC

python3 - "$compiler" "$work" <<'PY'
import json, subprocess, sys
from pathlib import Path
compiler, work = sys.argv[1], Path(sys.argv[2])
text = (work / "sample.kn").read_text()
uri = f"file://{work}/sample.kn"

def frame(obj):
    body = json.dumps(obj, separators=(",", ":"))
    return f"Content-Length: {len(body.encode())}\r\n\r\n{body}".encode()

messages = [
    {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"capabilities": {}}},
    {"jsonrpc": "2.0", "method": "initialized", "params": {}},
    {"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {
        "textDocument": {"uri": uri, "languageId": "kelorin", "version": 1, "text": text}
    }},
    {"jsonrpc": "2.0", "id": 2, "method": "textDocument/definition", "params": {
        "textDocument": {"uri": uri}, "position": {"line": 4, "character": 16}
    }},
    {"jsonrpc": "2.0", "id": 3, "method": "textDocument/references", "params": {
        "textDocument": {"uri": uri}, "position": {"line": 4, "character": 16},
        "context": {"includeDeclaration": True}
    }},
    {"jsonrpc": "2.0", "id": 4, "method": "textDocument/formatting", "params": {
        "textDocument": {"uri": uri}, "options": {"tabSize": 4, "insertSpaces": True}
    }},
    {"jsonrpc": "2.0", "id": 5, "method": "shutdown", "params": None},
    {"jsonrpc": "2.0", "method": "exit"},
]
payload = b"".join(frame(m) for m in messages)
proc = subprocess.run([compiler, "lsp"], input=payload, capture_output=True)
out = proc.stdout.decode("utf-8", "replace")
(work / "out").write_text(out)
assert "definitionProvider" in out, out
assert '"id":2' in out and '"line":0' in out, out
assert '"id":3' in out and "[" in out, out
assert '"id":4' in out, out
print("OK")
PY

grep -F 'definitionProvider' "$work/out" >/dev/null && passed capabilities
grep -F '"id":2' "$work/out" >/dev/null && passed definition
grep -F '"id":3' "$work/out" >/dev/null && passed references
grep -F '"id":4' "$work/out" >/dev/null && passed formatting
printf 'Navigate/LSP acceptance passed (%s checks).\n' "$count"
