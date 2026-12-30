#!/bin/sh
# ==========================================================================
# KELORIN / Native service profile acceptance
#
# File     : tests/native-service-profile.sh
# Purpose  : Document and verify ordinary / service / compiler output tiers.
# Contract : Applications share host limits; services may emit more assembly.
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
    while (i < 1000000) {
        {
            let piece = text_slice("abcdefghijklmnopqrstuvwxyz0123456789", 0, 16);
            total = total + length(piece);
        }
        i = i + 1;
    }
    print(total);
}
SOURCE

# Seed a native compiler and emit with --service / --compiler profiles.
"$compiler" selfhost native "$root/compiler/native/main.kn" -o "$work/seed" > /dev/null
case "$(uname -s)" in
    Linux) target=x86_64-linux ;;
    Darwin) target=x86_64-macos ;;
esac

for profile in ordinary service compiler; do
    flag=--$profile
    test "$profile" != ordinary || flag=
    "$work/seed" "$work/long.kn" "$work/$profile.s" "$target" $flag > /dev/null
done

# Applications read both limits from the host. Compilers keep fixed ones, so the
# environment cannot change what they produce.

for name in KELORIN_STEP_LIMIT KELORIN_MEMORY_LIMIT_MIB; do
    grep -F ".asciz \"$name\"" "$work/ordinary.s" > /dev/null
    grep -F ".asciz \"$name\"" "$work/service.s" > /dev/null
    if grep -F ".asciz \"$name\"" "$work/compiler.s" > /dev/null; then exit 1; fi
done
passed host_limits_by_profile
cmp "$work/ordinary.s" "$work/service.s"
passed service_shares_application_runtime

# Eight modules of text need more than one mebibyte of assembly.

text=$(awk 'BEGIN {for(i=0;i<32000;i++)printf "~"}')
: > "$work/wide.kn"
for part in 1 2 3 4 5 6 7 8; do
    printf 'export let text = "%s%s";\n' "$part" "$text" > "$work/part$part.kn"
    printf 'import "part%s.kn" as part%s;\n' "$part" "$part" >> "$work/wide.kn"
done
printf 'fn main() { print(length(part1.text) + length(part8.text)); }\n' >> "$work/wide.kn"
if "$work/seed" "$work/wide.kn" "$work/wide.s" "$target" > "$work/out" 2>&1; then exit 1; fi
grep -F 'Native assembly exceeds its selected byte limit' "$work/out" > /dev/null
test ! -e "$work/wide.s"
passed ordinary_assembly_ceiling
"$work/seed" "$work/wide.kn" "$work/wide.s" "$target" --service > /dev/null
cc "$work/wide.s" -o "$work/wide"
test "$("$work/wide")" = 64002
passed service_assembly_ceiling

# A long loop of temporaries must finish within a small heap.
"$compiler" native build "$work/long.kn" -o "$work/long" > /dev/null
KELORIN_MEMORY_LIMIT_MIB=2 "$work/long" > "$work/out"
test "$(cat "$work/out")" = "16000000"
passed long_reclaim_under_ordinary

printf 'Native service profile acceptance passed (%s checks).\n' "$count"
