#!/bin/sh
# © Orbis Elite, Inc.
set -eu
directory=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
. "$directory/common.sh"
test "$#" -le 1 || kn_fail 'Usage: verify.sh [application-bundle]'
kn_require_host
application=${1:-${KELORIN_APPLICATIONS_DIRECTORY:-"$HOME/Applications"}/Kelorin.app}
printf '%s\n' 'KELORIN · Application verification' '© Orbis Elite, Inc.'
kn_verify_bundle "$application"
printf '%s\n' 'PASS: bundle identity, resources, native architecture, and signatures.'
if command -v pluginkit >/dev/null 2>&1; then
    for identifier in org.kelorin.viewer.thumbnail org.kelorin.viewer.preview; do
        printf '\nHost extension listing: %s\n' "$identifier"
        pluginkit -m -A -D -i "$identifier" || printf '%s\n' 'No listing available.'
    done
fi
printf '\n%s\n' 'PENDING: inspect document icons, live thumbnails, and the preview pane on this desktop.'
printf '%s\n' 'A valid signature or extension listing alone does not establish visible preview behavior.'
