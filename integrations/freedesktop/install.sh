#!/bin/sh
# © Orbis Elite, Inc.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
data=${1:-${XDG_DATA_HOME:-"$HOME/.local/share"}}
case "$data" in /*) ;; *) printf '%s\n' 'Use an absolute data directory.' >&2; exit 2;; esac
case "$data" in *'"'*|*'\'*|*'%'*|*'$'*|*'`'*|*'
'*) printf '%s\n' 'The data path contains an unsupported desktop-entry character.' >&2; exit 2;; esac
command -v update-mime-database >/dev/null
for target in "$data/kelorin" "$data/mime/packages/kelorin.xml" "$data/thumbnailers/kelorin.thumbnailer" "$data/applications/org.kelorin.viewer.desktop" "$data/icons/hicolor/256x256/mimetypes/kelorin-source.png"; do
    if test -e "$target" || test -L "$target"; then
        printf '%s\n' "Refusing to overwrite existing integration: $target" >&2; exit 1
    fi
done
make -C "$root" all
mkdir -p "$data/kelorin/bin" "$data/mime/packages" "$data/thumbnailers" "$data/applications" "$data/icons/hicolor/256x256/mimetypes"
printf '%s\n' 'kelorin-desktop-integration-1' > "$data/kelorin/owner"
cp "$root/build/kelorin-preview" "$data/kelorin/bin/kelorin-preview"
cp "$root/integrations/freedesktop/thumbnail.sh" "$data/kelorin/bin/kelorin-thumbnail"
cp "$root/integrations/freedesktop/viewer.sh" "$data/kelorin/bin/kelorin-viewer"
chmod 755 "$data/kelorin/bin/kelorin-preview" "$data/kelorin/bin/kelorin-thumbnail" "$data/kelorin/bin/kelorin-viewer"
cp "$root/integrations/freedesktop/kelorin.xml" "$data/mime/packages/kelorin.xml"
printf '[Thumbnailer Entry]\nTryExec=%s/kelorin/bin/kelorin-thumbnail\nExec="%s/kelorin/bin/kelorin-thumbnail" %%i %%o %%s\nMimeType=text/x-kelorin;\n' "$data" "$data" > "$data/thumbnailers/kelorin.thumbnailer"
printf '[Desktop Entry]\nType=Application\nName=KELORIN Source Preview\nComment=Read source without executing it\nExec="%s/kelorin/bin/kelorin-viewer" %%f\nIcon=kelorin-source\nTerminal=false\nMimeType=text/x-kelorin;\nCategories=Development;\n' "$data" > "$data/applications/org.kelorin.viewer.desktop"
cp "$root/integrations/resources/kelorin-document-256.png" "$data/icons/hicolor/256x256/mimetypes/kelorin-source.png"
update-mime-database "$data/mime"
if command -v update-desktop-database >/dev/null; then update-desktop-database "$data/applications"; fi
printf '%s\n' "Installed in $data. Existing default applications were not changed."
