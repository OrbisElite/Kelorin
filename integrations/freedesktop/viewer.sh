#!/bin/sh
# © Orbis Elite, Inc.
set -eu
test "$#" -eq 1 || exit 2
root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
source=$(readlink -f -- "$1")
cache=${XDG_CACHE_HOME:-"$HOME/.cache"}/kelorin
mkdir -p "$cache"
temp=$(mktemp -d "$cache/preview.XXXXXXXX")
"$root/kelorin-preview" "$source" -o "$temp/source.html" --html
# Keep this private local preview available for the browser after the launcher exits.
xdg-open "$temp/source.html"
