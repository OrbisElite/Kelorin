#!/bin/sh
# © Orbis Elite, Inc.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
sh "$root/integrations/cocoa/doctor.sh"
mkdir -p "$root/build/reports"
log=$(mktemp "$root/build/reports/desktop-setup.log.XXXXXXXX")
printf 'Building, testing, and installing Kelorin. Log: %s\n' "$log"
if (
    make -C "$root" test &&
    sh "$root/integrations/cocoa/build.sh" &&
    sh "$root/integrations/cocoa/install.sh" &&
    sh "$root/integrations/cocoa/verify.sh"
) >"$log" 2>&1; then
    cat "$log"
    printf '\n%s\n' 'Setup completed. Open Kelorin once, then follow docs/desktop-setup.md to verify the visible results.'
else
    cat "$log" >&2
    printf '\nSetup stopped. Diagnostic log retained at: %s\n' "$log" >&2
    exit 1
fi
