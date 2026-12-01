#!/bin/sh
# © Orbis Elite, Inc.
set -eu
directory=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$directory/../.." && pwd)
output=${1:-"$root/Packages/Kelorin-Language.vsix"}
case "$output" in /*) ;; *) printf '%s\n' 'Use an absolute output path.' >&2; exit 1;; esac
test ! -e "$output" && test ! -L "$output" || { printf '%s\n' 'Existing package preserved.' >&2; exit 1; }
command -v zip >/dev/null
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
mkdir "$temp/extension"
cp "$directory/Packaging/extension.vsixmanifest" "$directory/Packaging/[Content_Types].xml" "$temp/"
for item in package.json extension.js kelorin.tmLanguage.json language-configuration.json kelorin-icon-theme.json kelorin-explorer-icon-theme.json snippets.json README.md LICENSE NOTICE Icons; do
    cp -R "$directory/$item" "$temp/extension/"
done
(cd "$temp" && zip -qr "$temp/package.vsix" extension.vsixmanifest '[Content_Types].xml' extension)
mkdir -p "$(dirname "$output")"
cp -n "$temp/package.vsix" "$output"
printf 'Built editor package: %s\n' "$output"
