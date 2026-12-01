#!/bin/sh
# ==========================================================================
# KELORIN / Desktop Workflow
#
# File     : tests/desktop-workflow.sh
# Purpose  : Verify desktop workflow contracts and regression behavior.
# Scope    : Independent, general-purpose Kelorin development.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
KELORIN_TEST_MKTEMP=$(command -v mktemp)
export KELORIN_TEST_MKTEMP
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
fixture="$temp/Project with spaces"
mkdir -p "$fixture/integrations" "$temp/Tools" "$temp/SDK"
cp -R "$root/integrations/cocoa" "$fixture/integrations/cocoa"
for item in \
    Symbols/Desktop/kelorin-symbol-orange-transparent.icns \
    Symbols/Desktop/kelorin-symbol-white-transparent.icns \
    Source/Desktop/kelorin-source-brand-light-transparent.icns \
    Developer/Desktop/kelorin-developer-brand-dark-transparent.icns
do
    mkdir -p "$fixture/Assets/$(dirname "$item")"
    cp "$root/Assets/$item" "$fixture/Assets/$item"
done
cat > "$temp/Tools/native-double" <<'SH'
#!/bin/sh
set -eu
tool=$(basename "$0")
case "$tool" in
    uname) case "${1:-}" in -s) printf '%s\n' "${KELORIN_TEST_HOST:-Darwin}";; -m) echo x86_64;; esac;;
    sw_vers) echo 14.0;;
    mktemp)
        for last do :; done
        case "$last" in *XXXXXX*) case "$last" in *XXXXXX) ;; *) exit 19;; esac;; esac
        exec "$KELORIN_TEST_MKTEMP" "$@";;
    xcrun)
        case "$*" in
            *--find*) echo fixture-compiler;;
            *--show-sdk-path*) printf '%s\n' "$KELORIN_TEST_SDK";;
            *)
                test "${KELORIN_TEST_FAIL:-}" != compile || exit 17
                while test "$#" -gt 0; do
                    if test "$1" = -o; then shift; printf '#!/bin/sh\nexit 0\n' > "$1"; chmod 755 "$1"; exit 0; fi
                    shift
                done
                exit 1;;
        esac;;
    make)
        test "$1" = -C
        if test "$3" = test; then test "${KELORIN_TEST_FAIL:-}" != tests; exit; fi
        mkdir -p "$2/build"
        printf 'fixture document icon\n' > "$2/build/KelorinDocument.icns";;
    codesign)
        case "$*" in *--force*) test "${KELORIN_TEST_FAIL:-}" != sign;; *) for last do :; done; test -d "$last";; esac;;
    plutil)
        for last do :; done
        test -s "$last"
        if test "$1" = -extract; then sed -n 's/.*<key>CFBundleIdentifier<\/key><string>\([^<]*\)<\/string>.*/\1/p' "$last"; fi;;
    lipo)
        test "$#" -eq 3
        test -f "$1"
        test "$2" = -verify_arch
        case "$3" in arm64|x86_64) ;; *) exit 20;; esac
        test "${KELORIN_TEST_FAIL:-}" != architecture;;
    ditto)
        if test "${KELORIN_TEST_FAIL:-}" = copy; then mkdir -p "$2"; echo partial > "$2/partial"; exit 18; fi
        cp -R "$1" "$2";;
    pluginkit) exit 0;;
esac
SH
chmod 755 "$temp/Tools/native-double"
for tool in uname sw_vers xcrun make codesign plutil lipo ditto pluginkit mktemp; do
    ln -s native-double "$temp/Tools/$tool"
done
PATH="$temp/Tools:$PATH"
export PATH
KELORIN_TEST_SDK="$temp/SDK"
KELORIN_APPLICATIONS_DIRECTORY="$temp/User applications"
export KELORIN_TEST_SDK KELORIN_APPLICATIONS_DIRECTORY
adapter="$fixture/integrations/cocoa"
expect_failure() {
    if "$@" > "$temp/failure.log" 2>&1; then
        printf 'Unexpected success: %s\n' "$*" >&2; exit 1
    fi
}
no_build_staging() {
    test ! -e "$fixture/build/desktop/.kelorin-build.lock"
    test -z "$(find "$fixture/build/desktop" -name '.kelorin-build.*' -print)"
}
expect_failure env KELORIN_TEST_HOST=Linux sh "$adapter/doctor.sh"
test ! -e "$fixture/build"
sh "$adapter/doctor.sh" > "$temp/doctor.log"
for failure in compile sign architecture; do
    expect_failure env KELORIN_TEST_FAIL="$failure" sh "$adapter/build.sh"
    test ! -e "$fixture/build/desktop/Kelorin.app"
    no_build_staging
done
sh "$adapter/build.sh" > "$temp/build.log"
no_build_staging
bundle="$fixture/build/desktop/Kelorin.app"
test -x "$bundle/Contents/MacOS/Kelorin"
printf 'preserve\n' > "$bundle/sentinel"
expect_failure sh "$adapter/build.sh"
test "$(cat "$bundle/sentinel")" = preserve
expect_failure env KELORIN_TEST_FAIL=copy sh "$adapter/install.sh"
test ! -e "$KELORIN_APPLICATIONS_DIRECTORY/Kelorin.app"
test ! -e "$KELORIN_APPLICATIONS_DIRECTORY/.kelorin-install.lock"
test -z "$(find "$KELORIN_APPLICATIONS_DIRECTORY" -name '.kelorin-install.*' -print)"
sh "$adapter/install.sh" > "$temp/install.log"
sh "$adapter/verify.sh" > "$temp/verify.log"
expect_failure sh "$adapter/install.sh"
test "$(cat "$KELORIN_APPLICATIONS_DIRECTORY/Kelorin.app/sentinel")" = preserve
mv "$bundle/Contents/Resources/KelorinDeveloper.icns" "$temp/saved.icns"
expect_failure sh "$adapter/verify.sh" "$bundle"
mv "$temp/saved.icns" "$bundle/Contents/Resources/KelorinDeveloper.icns"
cp "$bundle/Contents/Info.plist" "$temp/saved.plist"
sed 's/org.kelorin.viewer/org.unrelated.viewer/' "$temp/saved.plist" > "$bundle/Contents/Info.plist"
expect_failure sh "$adapter/verify.sh" "$bundle"
cp "$temp/saved.plist" "$bundle/Contents/Info.plist"
KELORIN_APPLICATIONS_DIRECTORY="$temp/Second applications"
mkdir -p "$KELORIN_APPLICATIONS_DIRECTORY"
ln -s "$bundle" "$KELORIN_APPLICATIONS_DIRECTORY/Kelorin.app"
expect_failure sh "$adapter/install.sh"
test -L "$KELORIN_APPLICATIONS_DIRECTORY/Kelorin.app"
rm -rf "$fixture/build"
KELORIN_APPLICATIONS_DIRECTORY="$temp/Setup applications"
expect_failure env KELORIN_TEST_FAIL=tests sh "$adapter/setup.sh"
test ! -e "$fixture/build/desktop/Kelorin.app"
test ! -e "$KELORIN_APPLICATIONS_DIRECTORY/Kelorin.app"
test -n "$(find "$fixture/build/reports" -name 'desktop-setup.log.*' -print)"
sh "$adapter/setup.sh" > "$temp/setup.log"
test -x "$KELORIN_APPLICATIONS_DIRECTORY/Kelorin.app/Contents/MacOS/Kelorin"
# Updating must preserve a working installation when a replacement fails.
installed="$KELORIN_APPLICATIONS_DIRECTORY/Kelorin.app"
printf 'installed sentinel\n' > "$installed/sentinel"
expect_failure env KELORIN_TEST_FAIL=compile sh "$adapter/update.sh"
test "$(cat "$installed/sentinel")" = 'installed sentinel'
expect_failure env KELORIN_TEST_FAIL=copy sh "$adapter/update.sh"
test "$(cat "$installed/sentinel")" = 'installed sentinel'
sh "$adapter/update.sh" > "$temp/update.log"
test -x "$installed/Contents/MacOS/Kelorin"
test ! -e "$installed/sentinel"
test -n "$(find "$KELORIN_APPLICATIONS_DIRECTORY" -path '*/Kelorin.app.saved/sentinel' -print)"
printf '%s\n' 'PASS: simulated desktop workflow; host checks, failure cleanup, identity/resource validation, collision protection, diagnostic logs, and setup sequencing.'
printf '%s\n' 'Native compilation, signing validity, and visible desktop behavior were not tested by these doubles.'
