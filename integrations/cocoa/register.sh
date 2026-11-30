#!/bin/sh
# © Orbis Elite, Inc.
set -eu
directory=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
. "$directory/common.sh"
kn_require_host
application=${1:-"$HOME/Applications/Kelorin.app"}
kn_verify_bundle "$application"
for kind in Thumbnail Preview; do
    extension="$application/Contents/PlugIns/Kelorin$kind.appex"
    test -d "$extension" || kn_fail "Missing extension: $extension"
    /usr/bin/pluginkit -a "$extension"
done
for identifier in org.kelorin.viewer.thumbnail org.kelorin.viewer.preview; do
    printf '\n%s\n' "$identifier"
    listing=$(/usr/bin/pluginkit -m -A -D -i "$identifier")
    if test -z "$listing"; then
        kn_fail "Registration could not be confirmed: $identifier"
    fi
    printf '%s\n' "$listing"
done
printf '\n%s\n' 'Extension entries found. Finder thumbnails and icons still require visual verification.'
