#!/bin/sh
# © Orbis Elite, Inc.
# Build and verify before replacing the local development application.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
. "$root/integrations/cocoa/common.sh"
kn_require_host
kn_require_tools
applications=${KELORIN_APPLICATIONS_DIRECTORY:-"$HOME/Applications"}
case "$applications" in /*) ;; *) kn_fail 'Use an absolute applications directory.';; esac
target="$applications/Kelorin.app"
test ! -L "$target" || kn_fail 'An application symlink was preserved.'
if test -e "$target"; then kn_verify_bundle "$target"; fi
make -C "$root" test
mkdir -p "$root/build/reports"
backup=$(mktemp -d "$root/build/reports/desktop-update.XXXXXXXX")
output="$root/build/desktop/Kelorin.app"
if test -e "$output" || test -L "$output"; then
    mv "$output" "$backup/Kelorin.build.saved"
fi
if ! sh "$root/integrations/cocoa/build.sh"; then
    if test -e "$backup/Kelorin.build.saved" && test ! -e "$output"; then
        mv "$backup/Kelorin.build.saved" "$output"
    fi
    kn_fail "Build failed; the installed application was not changed. Backup: $backup"
fi
mkdir -p "$applications"
saved=
if test -e "$target"; then
    saved=$(mktemp -d "$applications/Kelorin-backup.XXXXXXXX")
    mv "$target" "$saved/Kelorin.app.saved"
fi
if ! sh "$root/integrations/cocoa/install.sh"; then
    if test -n "$saved" && test ! -e "$target" && test ! -L "$target"; then
        mv "$saved/Kelorin.app.saved" "$target"
    fi
    kn_fail "Installation failed. Previous application backup: ${saved:-none}"
fi
sh "$root/integrations/cocoa/verify.sh"
printf 'Update completed. Build backup: %s\nApplication backup: %s\n' "$backup" "${saved:-none}"
printf '%s\n' 'Open Kelorin once, then test a newly copied source file in the file manager.'
