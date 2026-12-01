#!/bin/sh
# © Orbis Elite, Inc.
# Package host kelorin binary + checksum. Signing is recorded only when
# KELORIN_SIGN_COMMAND is set to an owner-controlled signing wrapper.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
engine="$root/build/kelorin"
if test ! -x "$engine"; then
  echo "build/kelorin missing; run make engine first" >&2
  exit 1
fi
version=$("$engine" identity --json | sed -n 's/.*"compiler":"\([^"]*\)".*/\1/p')
host=$(uname -s | tr '[:upper:]' '[:lower:]')
arch=$(uname -m)
stamp=$(date -u +%Y%m%d)
name="kelorin-${version}-${host}-${arch}-${stamp}"
out="$root/build/dist"
mkdir -p "$out/$name/bin"
cp "$engine" "$out/$name/bin/kelorin"
printf '%s\n' "Kelorin ${version} binary distribution" "© Orbis Elite, Inc." \
  "Host: ${host}/${arch}" "Portal deferred until language release gate." \
  > "$out/$name/DISTRIBUTION.txt"
if test -f "$root/Packages/Kelorin-Language.vsix"; then
  mkdir -p "$out/$name/Packages"
  cp "$root/Packages/Kelorin-Language.vsix" "$out/$name/Packages/"
fi
archive="$out/${name}.tar.gz"
tar -C "$out" -czf "$archive" "$name"
(
  cd "$out"
  shasum -a 256 "$(basename "$archive")" > "${name}.sha256"
)
if test -n "${KELORIN_SIGN_COMMAND:-}"; then
  # Owner-supplied signer; no claim is made when unset.
  sh -c "$KELORIN_SIGN_COMMAND \"\$1\"" -- "$archive"
  printf 'Signed with KELORIN_SIGN_COMMAND\n' > "$out/${name}.signed.txt"
else
  printf 'Checksum-only distribution (signing identity not configured)\n' \
    > "$out/${name}.unsigned.txt"
fi
printf 'Wrote %s\n' "$archive"
cat "$out/${name}.sha256"
