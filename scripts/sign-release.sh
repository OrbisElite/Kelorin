#!/bin/sh
# © Orbis Elite, Inc.
# Sign a release archive when KELORIN_SIGN_COMMAND is configured.
# Without a signer, writes an explicit unsigned attestation (not a fake signature).
set -eu
archive=${1:-}
if test -z "$archive" || test ! -f "$archive"; then
  echo "usage: scripts/sign-release.sh <archive.tar.gz>" >&2
  exit 2
fi
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
sum="$archive.sha256"
(
  cd "$(dirname "$archive")"
  shasum -a 256 "$(basename "$archive")" > "$(basename "$sum")"
)
if test -n "${KELORIN_SIGN_COMMAND:-}"; then
  sh -c "$KELORIN_SIGN_COMMAND \"\$1\"" -- "$archive"
  printf 'signed\ncommand=%s\narchive=%s\n' "$KELORIN_SIGN_COMMAND" "$(basename "$archive")" \
    > "$archive.sigmeta"
  printf 'PASS: signed %s\n' "$archive"
else
  printf 'unsigned\nreason=KELORIN_SIGN_COMMAND unset\narchive=%s\nchecksum_file=%s\n' \
    "$(basename "$archive")" "$(basename "$sum")" > "$archive.unsigned"
  printf 'PASS: checksum-only attestation for %s (set KELORIN_SIGN_COMMAND to sign)\n' "$archive"
fi
