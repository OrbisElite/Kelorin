#!/bin/sh
# © Orbis Elite, Inc.
# Shared checks for local development builds and installations.

kn_fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }

kn_require_host() {
    test "$(uname -s)" = Darwin || kn_fail 'This workflow requires its native desktop system. No files were installed.'
    case "$(uname -m)" in arm64|x86_64) ;; *) kn_fail 'This build supports arm64 and x86_64 hosts.';; esac
}

kn_require_tools() {
    for tool in xcrun make codesign plutil ditto lipo; do
        command -v "$tool" >/dev/null 2>&1 || kn_fail "Required development tool is unavailable: $tool"
    done
    xcrun --sdk macosx --find clang >/dev/null 2>&1 || kn_fail 'The selected SDK cannot locate the native compiler.'
    kn_sdk=$(xcrun --sdk macosx --show-sdk-path) || kn_fail 'No native SDK is selected.'
    test -d "$kn_sdk" || kn_fail 'The selected SDK directory is unavailable.'
}

kn_identifier() { plutil -extract CFBundleIdentifier raw -o - "$1"; }

kn_verify_bundle() {
    kn_bundle=$1
    test -d "$kn_bundle" && test ! -L "$kn_bundle" || kn_fail 'A complete application bundle is required.'
    kn_info="$kn_bundle/Contents/Info.plist"
    plutil -lint "$kn_info" >/dev/null || kn_fail 'Application metadata is invalid.'
    test "$(kn_identifier "$kn_info")" = org.kelorin.viewer || kn_fail 'Application identity does not match Kelorin.'
    test -x "$kn_bundle/Contents/MacOS/Kelorin" || kn_fail 'The application executable is missing.'
    lipo "$kn_bundle/Contents/MacOS/Kelorin" -verify_arch "$(uname -m)" || kn_fail 'Application architecture does not match this host.'
    for resource in KelorinSource.icns KelorinDocument.icns KelorinDeveloper.icns; do
        test -s "$kn_bundle/Contents/Resources/$resource" || kn_fail "Missing application artwork: $resource"
    done
    for kind in Thumbnail Preview; do
        kn_extension="$kn_bundle/Contents/PlugIns/Kelorin$kind.appex"
        kn_expected=$(printf '%s' "$kind" | tr '[:upper:]' '[:lower:]')
        plutil -lint "$kn_extension/Contents/Info.plist" >/dev/null || kn_fail "Invalid $kind metadata."
        test "$(kn_identifier "$kn_extension/Contents/Info.plist")" = "org.kelorin.viewer.$kn_expected" || kn_fail "Unexpected $kind identity."
        test -x "$kn_extension/Contents/MacOS/Kelorin$kind" || kn_fail "Missing $kind executable."
        test -s "$kn_extension/Contents/Resources/KelorinSource.icns" || kn_fail "Missing $kind artwork."
        test -s "$kn_extension/Contents/Resources/KelorinBadge.icns" || kn_fail "Missing $kind exterior badge artwork."
        lipo "$kn_extension/Contents/MacOS/Kelorin$kind" -verify_arch "$(uname -m)" || kn_fail "Unexpected $kind architecture."
        codesign --verify --strict "$kn_extension" || kn_fail "$kind signature verification failed."
    done
    codesign --verify --deep --strict "$kn_bundle" || kn_fail 'Application signature verification failed.'
}
