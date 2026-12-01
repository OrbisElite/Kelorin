#!/bin/sh
# © Orbis Elite, Inc.
# Build a clean source distribution with checksums (no portal artifacts).
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
version=$("$root/build/kelorin" identity --json 2>/dev/null | sed -n 's/.*"compiler":"\([^"]*\)".*/\1/p' || true)
if test -z "$version"; then
  version=0.13.0
fi
stamp=$(date -u +%Y%m%d)
name="kelorin-${version}-src-${stamp}"
out="$root/build/dist"
archive="$out/${name}.tar.gz"
checksums="$out/${name}.sha256"

mkdir -p "$out"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT HUP INT TERM

# Copy a release-safe tree (exclude build artifacts and editor caches).
(
  cd "$root"
  tar -cf - \
    --exclude='./build' \
    --exclude='./.git' \
    --exclude='./target' \
    --exclude='./Packages/*.vsix' \
    --exclude='**/.DS_Store' \
    .
) | (cd "$tmp" && mkdir "$name" && tar -xf - -C "$name")

# Always ship the current VSIX and identity note inside the archive.
mkdir -p "$tmp/$name/Packages"
if test -f "$root/Packages/Kelorin-Language.vsix"; then
  cp "$root/Packages/Kelorin-Language.vsix" "$tmp/$name/Packages/"
fi
printf '%s\n' "Kelorin ${version} source distribution" "© Orbis Elite, Inc." "Portal/Control Center deferred until language release gate." \
  > "$tmp/$name/DISTRIBUTION.txt"

tar -C "$tmp" -czf "$archive" "$name"
(
  cd "$out"
  shasum -a 256 "$(basename "$archive")" > "$(basename "$checksums")"
)

printf 'Wrote %s\n' "$archive"
printf 'Wrote %s\n' "$checksums"
cat "$checksums"
