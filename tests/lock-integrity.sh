#!/bin/sh
# ==========================================================================
# KELORIN / Lock integrity and require-lock policy
#
# File     : tests/lock-integrity.sh
# Purpose  : Verify optional lock digests and KELORIN_REQUIRE_LOCK policy.
# Contract : Missing lock OK by default; required mode fails closed.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: lock integrity %s\n' "$1"; }

"$compiler" init "$work/proj" > /dev/null
(
  cd "$work/proj"
  unset KELORIN_REQUIRE_LOCK
  "$compiler" project check . > /dev/null
)
passed missing_lock_optional

(
  cd "$work/proj"
  if KELORIN_REQUIRE_LOCK=1 "$compiler" project check . > /dev/null 2>"$work/err"; then
    exit 1
  fi
  grep -F 'KELORIN_REQUIRE_LOCK' "$work/err" > /dev/null
)
passed require_lock_missing_fails

# Build a lock for main.kn using the engine's sha256 via a tiny helper.
python3 - <<PY
import hashlib, pathlib
root = pathlib.Path("$work/proj")
data = (root / "main.kn").read_bytes()
digest = hashlib.sha256(data).hexdigest()
(root / "kelorin.lock").write_text(
    '{\n  "lockVersion": "1",\n  "packages": [{"path": "main.kn", "digest": "sha256-%s"}]\n}\n' % digest
)
PY

(
  cd "$work/proj"
  KELORIN_REQUIRE_LOCK=1 "$compiler" project check . > /dev/null
)
passed require_lock_valid

python3 - <<PY
from pathlib import Path
p = Path("$work/proj/kelorin.lock")
p.write_text(p.read_text().replace("sha256-", "sha256-dead"))
PY

(
  cd "$work/proj"
  if KELORIN_REQUIRE_LOCK=1 "$compiler" project check . > /dev/null 2>"$work/err"; then
    exit 1
  fi
  grep -F 'digest mismatch' "$work/err" > /dev/null
)
passed require_lock_mismatch_fails

(
  cd "$work/proj"
  printf 'export fn greeting() { return "Halo"; }\nfn main() { print(greeting()); }\n' > main.kn
  "$compiler" project lock . > /dev/null
  KELORIN_REQUIRE_LOCK=1 "$compiler" project check . > /dev/null
  python3 - <<PY
import hashlib, pathlib
root = pathlib.Path("$work/proj")
digest = hashlib.sha256((root / "main.kn").read_bytes()).hexdigest()
text = (root / "kelorin.lock").read_text()
if "sha256-" + digest not in text or "sha256-dead" in text:
    raise SystemExit("lock refresh did not rewrite the package digest")
PY
)
passed lock_refresh_rewrites_digest

python3 - <<PY
import hashlib, pathlib
root = pathlib.Path("$work/proj")
digest = hashlib.sha256((root / "main.kn").read_bytes()).hexdigest()
(root / "kelorin.lock").write_text(
    '{\n  "lockVersion": "1",\n  "packages": [{"digest": "sha256-stale", "path": "main.kn"}]\n}\n'
)
PY
(
  cd "$work/proj"
  "$compiler" project lock . > /dev/null
  KELORIN_REQUIRE_LOCK=1 "$compiler" project check . > /dev/null
)
passed lock_refresh_accepts_digest_before_path

printf 'Lock integrity acceptance passed (%s checks).\n' "$count"
