#!/bin/sh
# ==========================================================================
# KELORIN / Offline package client
#
# File     : tests/packages.sh
# Purpose  : Verify lock inspection and local-mirror restore.
# Contract : No network; digest mismatch never publishes mirror bytes.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: packages %s\n' "$1"; }

"$compiler" init "$work/proj" > /dev/null
mkdir "$work/mirror"
cp "$work/proj/main.kn" "$work/mirror/main.kn"

if "$compiler" package verify "$work/proj" > /dev/null 2>"$work/err"; then
  exit 1
fi
grep -F 'kelorin.lock is required' "$work/err" > /dev/null
passed verify_requires_lock

python3 - <<PY
import hashlib, pathlib
root = pathlib.Path("$work/proj")
digest = hashlib.sha256((root / "main.kn").read_bytes()).hexdigest()
(root / "kelorin.lock").write_text(
    '{\n  "lockVersion": "1",\n  "packages": [{"path": "main.kn", "digest": "sha256-%s"}]\n}\n' % digest
)
PY

"$compiler" package verify "$work/proj" > "$work/out"
grep -F 'Verified 1 packages.' "$work/out" > /dev/null
passed verify_accepts_matching_lock

rm "$work/proj/main.kn"
"$compiler" package install "$work/proj" "$work/mirror" > "$work/out"
grep -F 'restored 1' "$work/out" > /dev/null
"$compiler" package verify "$work/proj" > /dev/null
"$compiler" project check "$work/proj" > /dev/null
passed install_restores_missing_file

printf 'tampered\n' > "$work/proj/main.kn"
"$compiler" package install "$work/proj" "$work/mirror" > "$work/out"
grep -F 'restored 1' "$work/out" > /dev/null
cmp "$work/proj/main.kn" "$work/mirror/main.kn"
passed install_replaces_mismatched_file

"$compiler" package install "$work/proj" "$work/mirror" > "$work/out"
grep -F 'already present 1' "$work/out" > /dev/null
passed install_keeps_matching_file

rm "$work/proj/main.kn"
printf 'wrong mirror\n' > "$work/mirror/main.kn"
if "$compiler" package install "$work/proj" "$work/mirror" > /dev/null 2>"$work/err"; then
  exit 1
fi
grep -F 'package mirror digest mismatch' "$work/err" > /dev/null
test ! -e "$work/proj/main.kn"
passed install_rejects_mirror_mismatch

printf 'Package acceptance passed (%s checks).\n' "$count"
