#!/bin/sh
# © Orbis Elite, Inc.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM

printf 'fn main() {  \r\nprint(1);   \r\n}\r\n' > "$work/a.kn"
"$compiler" format "$work/a.kn" >/dev/null
"$compiler" format "$work/a.kn" --check
python3 - "$work/a.kn" <<'PY'
import sys
from pathlib import Path
text = Path(sys.argv[1]).read_text()
assert "\r" not in text, text
assert text.endswith("\n"), text
assert "    print(1);" in text, text
for line in text.split("\n"):
    if line:
        assert not line.endswith(" ") and not line.endswith("\t"), line
print("PASS: format hygiene and indent")
PY
