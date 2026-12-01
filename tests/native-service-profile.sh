#!/bin/sh
# ==========================================================================
# KELORIN / Native service profile acceptance
#
# File     : tests/native-service-profile.sh
# Purpose  : Document and verify ordinary / service / compiler capacity tiers.
# Contract : Service profile emits a 256 MiB arena; ordinary stays 64 MiB.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native service profile %s\n' "$1"; }

case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native service profile requires an x86-64 target host.\n'; exit 0 ;;
esac

cat > "$work/long.kn" <<'SOURCE'
fn main() {
    var i = 0;
    var total = 0;
    while (i < 3000) {
        {
            let piece = text_slice("abcdefghijklmnopqrstuvwxyz0123456789", 0, 16);
            total = total + length(piece);
        }
        i = i + 1;
    }
    print(total);
}
SOURCE

"$compiler" native emit "$work/long.kn" -o "$work/ordinary.s" > /dev/null
grep -F '67108864' "$work/ordinary.s" > /dev/null
passed ordinary_arena_limit

# Seed a native compiler and emit with --service / --compiler profiles.
"$compiler" selfhost native "$root/compiler/native/main.kn" -o "$work/seed" > /dev/null
case "$(uname -s)" in
    Linux) target=x86_64-linux ;;
    Darwin) target=x86_64-macos ;;
esac

"$work/seed" "$work/long.kn" "$work/service.s" "$target" --service > /dev/null
grep -F '268435456' "$work/service.s" > /dev/null
passed service_arena_limit

"$work/seed" "$work/long.kn" "$work/compiler.s" "$target" --compiler > /dev/null
grep -F '536870912' "$work/compiler.s" > /dev/null
passed compiler_arena_limit

# Long reclaim loop must complete under ordinary budget.
"$compiler" native build "$work/long.kn" -o "$work/long" > /dev/null
"$work/long" > "$work/out"
test "$(cat "$work/out")" = "48000"
passed long_reclaim_under_ordinary

printf 'Native service profile acceptance passed (%s checks).\n' "$count"
