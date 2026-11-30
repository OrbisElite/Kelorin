#!/bin/sh
# © Orbis Elite, Inc.
set -eu
data=${1:-${XDG_DATA_HOME:-"$HOME/.local/share"}}
case "$data" in /*) ;; *) exit 2;; esac
test -f "$data/kelorin/owner" || { printf '%s\n' 'No owned integration found.' >&2; exit 1; }
test "$(head -n 1 "$data/kelorin/owner")" = kelorin-desktop-integration-1 || exit 1
# Retain files for recovery instead of deleting installed artifacts.
backup=$(mktemp -d "$data/kelorin-backup.XXXXXXXX")
for relative in mime/packages/kelorin.xml thumbnailers/kelorin.thumbnailer applications/org.kelorin.viewer.desktop icons/hicolor/256x256/mimetypes/kelorin-source.png; do
    if test -e "$data/$relative"; then
        mkdir -p "$backup/$(dirname "$relative")"
        mv -- "$data/$relative" "$backup/$relative"
    fi
done
mv -- "$data/kelorin" "$backup/kelorin"
update-mime-database "$data/mime"
if command -v update-desktop-database >/dev/null; then update-desktop-database "$data/applications"; fi
printf '%s\n' "Integration removed; recoverable files retained in $backup. Preview cache was not removed."
