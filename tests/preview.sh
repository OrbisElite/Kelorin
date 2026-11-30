#!/bin/sh
# ==========================================================================
# KELORIN / Preview
#
# File     : tests/preview.sh
# Purpose  : Verify preview contracts and regression behavior.
# Scope    : Independent, general-purpose Kelorin development.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
preview=${KELORIN_PREVIEW_EXECUTABLE:-"$root/build/kelorin-preview"}
temp=$(mktemp -d)
# Keep diagnostic artifacts on failure; remove only known temporary outputs on success.
printf '%s\n' 'while (true) { print("<script>&\"hello\""); }' > "$temp/source.kn"
"$preview" "$temp/source.kn" -o "$temp/source.html" --html
"$preview" "$temp/source.kn" -o "$temp/source.png" 128
test "$(od -An -tx1 -N8 "$temp/source.png" | tr -d ' \n')" = 89504e470d0a1a0a
test "$(od -An -tx1 -j16 -N8 "$temp/source.png" | tr -d ' \n')" = 0000008000000080
grep -q 'KELORIN' "$temp/source.html"
grep -q '&lt;script&gt;&amp;' "$temp/source.html"
grep -q 'Content-Security-Policy' "$temp/source.html"
if grep -q '<script>' "$temp/source.html"; then exit 1; fi
cp "$temp/source.png" "$temp/before.png"
if "$preview" "$temp/source.kn" -o "$temp/source.png" 128 2>/dev/null; then exit 1; fi
cmp "$temp/before.png" "$temp/source.png"
for size in 0 15 1025 invalid; do
    if "$preview" "$temp/source.kn" -o "$temp/invalid.png" "$size" 2>/dev/null; then exit 1; fi
    test ! -e "$temp/invalid.png"
done
dd if=/dev/zero of="$temp/large.kn" bs=65537 count=1 2>/dev/null
if "$preview" "$temp/large.kn" -o "$temp/large.png" 2>/dev/null; then exit 1; fi
test ! -e "$temp/large.png"
printf '%s\n' 'PASS: PNG dimensions, HTML escaping, inert source, size limits, and overwrite protection'
rm "$temp/source.kn" "$temp/source.html" "$temp/source.png" "$temp/before.png" "$temp/large.kn"
rmdir "$temp"
