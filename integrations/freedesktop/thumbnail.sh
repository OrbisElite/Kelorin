#!/bin/sh
# © Orbis Elite, Inc.
set -eu
test "$#" -eq 3 || exit 2
root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
source=$(readlink -f -- "$1")
output=$(readlink -m -- "$2")
test "$source" != "$output" || exit 1
# The desktop may pre-create its output. Render privately before replacing that output.
temp=$(mktemp -d)
trap 'rm -f "$temp/thumbnail.png"; rmdir "$temp"' EXIT HUP INT TERM
"$root/kelorin-preview" "$source" -o "$temp/thumbnail.png" "$3"
mv -- "$temp/thumbnail.png" "$output"
