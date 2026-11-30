#!/bin/sh
# © Orbis Elite, Inc.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
. "$root/integrations/cocoa/common.sh"
kn_require_host
source="$root/build/desktop/Kelorin.app"
applications=${KELORIN_APPLICATIONS_DIRECTORY:-"$HOME/Applications"}
case "$applications" in /*) ;; *) kn_fail 'Use an absolute applications directory.';; esac
target="$applications/Kelorin.app"
test ! -e "$target" && test ! -L "$target" || kn_fail 'Existing application preserved. Move it aside before installation.'
kn_verify_bundle "$source"
mkdir -p "$applications"
lock="$applications/.kelorin-install.lock"
mkdir "$lock" 2>/dev/null || kn_fail 'Another installation or an interrupted installation owns the installation lock.'
stage=
cleanup() {
    test -z "$stage" || rm -rf "$stage"
    rmdir "$lock"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' HUP TERM
stage=$(mktemp -d "$applications/.kelorin-install.XXXXXXXX")
ditto "$source" "$stage/Kelorin.app"
kn_verify_bundle "$stage/Kelorin.app"
test ! -e "$target" && test ! -L "$target" || kn_fail 'An application appeared during installation; it was preserved.'
mv "$stage/Kelorin.app" "$target"
printf '%s\n' "Installed development bundle: $target" 'Open it once, then follow the desktop acceptance guide.' 'Existing file-opening defaults were not changed. Remove this application by moving it to Trash.'
