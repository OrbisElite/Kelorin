#!/bin/sh
# ==========================================================================
# KELORIN / Editor package build
#
# File     : integrations/editors/build.sh
# Purpose  : Pack the editor files into one installable archive.
# Contract : Never replaces an existing archive. Equal sources give an
#            identical archive, so its checksum can be published.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
directory=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$directory/../.." && pwd)
output=${1:-"$root/Packages/Kelorin-Language.vsix"}
case "$output" in /*) ;; *) printf '%s\n' 'Use an absolute output path.' >&2; exit 1;; esac
test ! -e "$output" && test ! -L "$output" || { printf '%s\n' 'Existing package preserved.' >&2; exit 1; }
command -v zip >/dev/null
cmp -s "$directory/kelorin.tmLanguage.json" "$root/integrations/grammars/kelorin.tmLanguage.json" || {
    printf '%s\n' 'The grammar copies differ. Run: node integrations/grammars/sync.cjs' >&2; exit 1; }
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT HUP INT TERM
mkdir "$temp/extension"
cp "$directory/Packaging/extension.vsixmanifest" "$directory/Packaging/[Content_Types].xml" "$temp/"
for item in package.json extension.js documents.js providers.js server.js kelorin.tmLanguage.json language-configuration.json kelorin-icon-theme.json kelorin-explorer-icon-theme.json snippets.json README.md LICENSE LICENSE-MIT LICENSE-APACHE NOTICE Icons; do
    cp -R "$directory/$item" "$temp/extension/"
done
rm -f "$temp/extension/Icons/.DS_Store"
# Fixed times, modes, and order keep the archive reproducible.
find "$temp/extension" -type d -exec chmod 755 {} +
find "$temp" -type f -exec chmod 644 {} +
find "$temp" -exec env TZ=UTC touch -t 202601010000 {} +
(
    cd "$temp"
    { printf '%s\n' extension.vsixmanifest '[Content_Types].xml'
      find extension -type f | LC_ALL=C sort
    } | TZ=UTC zip -qX "$temp/package.vsix" -@
)
mkdir -p "$(dirname "$output")"
cp -n "$temp/package.vsix" "$output"
printf 'Built editor package: %s\n' "$output"
