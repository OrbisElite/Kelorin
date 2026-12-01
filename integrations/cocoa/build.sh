#!/bin/sh
# © Orbis Elite, Inc.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
. "$root/integrations/cocoa/common.sh"
kn_require_host
kn_require_tools
parent="$root/build/desktop"
output="$parent/Kelorin.app"
test ! -e "$output" && test ! -L "$output" || kn_fail 'Build output already exists. Preserve it before rebuilding.'
mkdir -p "$parent"
lock="$parent/.kelorin-build.lock"
mkdir "$lock" 2>/dev/null || kn_fail 'Another build or an interrupted build owns the build lock.'
stage=
cleanup() {
    test -z "$stage" || rm -rf "$stage"
    rmdir "$lock"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' HUP TERM
stage=$(mktemp -d "$parent/.kelorin-build.XXXXXXXX")
bundle="$stage/Kelorin.app"
make -C "$root" icons
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources" "$bundle/Contents/PlugIns"
cp "$root/integrations/cocoa/Info.plist" "$bundle/Contents/Info.plist"
cp "$root/build/KelorinDocument.icns" "$bundle/Contents/Resources/KelorinSource.icns"
cp "$root/Assets/Developer/Desktop/kelorin-developer-brand-dark-transparent.icns" "$bundle/Contents/Resources/KelorinDeveloper.icns"
cp "$root/build/KelorinDocument.icns" "$bundle/Contents/Resources/KelorinDocument.icns"
cp "$root/Assets/Symbols/Desktop/kelorin-symbol-orange-transparent.icns" "$bundle/Contents/Resources/KelorinBadge.icns"
cp "$root/Assets/Symbols/Desktop/kelorin-symbol-white-transparent.icns" "$bundle/Contents/Resources/KelorinBadgeWhite.icns"
architecture=$(uname -m)
case "$architecture" in arm64) minimum=11.0;; *) minimum=10.15;; esac
xcrun --sdk macosx clang -isysroot "$kn_sdk" -arch "$architecture" -fobjc-arc "-mmacosx-version-min=$minimum" -framework Cocoa \
    "$root/integrations/cocoa/Viewer.m" "$root/integrations/cocoa/SourceView.m" -o "$bundle/Contents/MacOS/Kelorin"
identity=${KELORIN_SIGN_IDENTITY:--}
for kind in Thumbnail Preview; do
    extension="$bundle/Contents/PlugIns/Kelorin$kind.appex"
    mkdir -p "$extension/Contents/MacOS" "$extension/Contents/Resources"
    cp "$root/integrations/cocoa/$kind.plist" "$extension/Contents/Info.plist"
    cp "$bundle/Contents/Resources/KelorinSource.icns" "$extension/Contents/Resources/KelorinSource.icns"
    cp "$bundle/Contents/Resources/KelorinBadge.icns" "$extension/Contents/Resources/KelorinBadge.icns"
    cp "$bundle/Contents/Resources/KelorinBadgeWhite.icns" "$extension/Contents/Resources/KelorinBadgeWhite.icns"
    xcrun --sdk macosx clang -isysroot "$kn_sdk" -arch "$architecture" -fobjc-arc -fapplication-extension "-mmacosx-version-min=$minimum" \
        -e _NSExtensionMain -framework Foundation -framework Cocoa -framework Quartz -framework QuickLookThumbnailing \
        "$root/integrations/cocoa/$kind.m" "$root/integrations/cocoa/SourceView.m" -o "$extension/Contents/MacOS/Kelorin$kind"
    codesign --force --sign "$identity" --entitlements "$root/integrations/cocoa/Entitlements.plist" "$extension"
done
codesign --force --sign "$identity" --entitlements "$root/integrations/cocoa/Entitlements.plist" "$bundle"
kn_verify_bundle "$bundle"
test ! -e "$output" && test ! -L "$output" || kn_fail 'Output appeared during the build; it was preserved.'
mv "$bundle" "$output"
printf '%s\n' "Built and verified development bundle: $output" 'Nothing has been installed. Distribution signing and desktop acceptance remain separate steps.'
