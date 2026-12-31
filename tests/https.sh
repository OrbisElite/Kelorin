#!/bin/sh
# ==========================================================================
# KELORIN / https acceptance
#
# File     : tests/https.sh
# Purpose  : Serve https to another TLS client while silent, broken, and
#            disconnecting clients are present, in every execution path.
# Contract : Loopback only, with certificates created for this run. The service
#            ends normally after its last client.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
data="$root/tests/data/tls"
unset KELORIN_TLS_LIBRARY

for tool in python3 "${OPENSSL:-openssl}"; do
    if ! command -v "$tool" > /dev/null; then printf 'SKIP: https tests need %s.\n' "$tool"; exit 0; fi
done
if ! python3 -c 'import ssl' 2> /dev/null; then printf 'SKIP: https tests need python3 with TLS.\n'; exit 0; fi

work=$(mktemp -d)
service=
trap 'if [ -n "$service" ]; then kill "$service" 2>/dev/null || :; fi; rm -r "$work"' EXIT HUP INT TERM
files="$work/test files"
mkdir "$files"
if ! sh "$data/authority.sh" "$files" > "$work/log" 2>&1; then cat "$work/log"; exit 1; fi

"$compiler" format "$data/service.kn" --check
"$compiler" compile "$data/service.kn" -o "$work/bytecode" > /dev/null
paths=bytecode
case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64)
        paths="bytecode native stressed"
        "$compiler" native build "$data/service.kn" -o "$work/native" > /dev/null
        KELORIN_STRESS_COMPILER=$compiler sh "$root/tests/native-stress.sh" native build "$data/service.kn" -o "$work/stressed" > /dev/null
        ;;
    *) printf 'SKIP: native https requires an x86-64 target host.\n' ;;
esac

start() {
    if [ "$path" = bytecode ]; then exec "$compiler" execute "$work/bytecode" -- "$@"; fi
    exec "$work/$path" "$@"
}

port=$((30000 + $$ % 6000 * 2))
path=bytecode
if (start crowd "$files" "$port" 1) 2>&1 | grep -q tls_unavailable; then
    printf 'SKIP: https tests need a TLS library of the host with server support.\n'
    exit 0
fi

for path in $paths; do
    printf 'Path: %s\n' "$path"
    port=$((port + 2))
    # Stress mode collects constantly, so it receives fewer clients and more time.
    limit=1500
    visits=3000
    prompt=0.6
    count=100
    if [ "$path" = stressed ]; then limit=6000; visits=100; prompt=4; count=10; fi
    (start serve "$files" "$port" "$limit") > "$work/output" & service=$!
    if ! python3 "$data/visitors.py" "$files" "$port" "$limit" "$service" "$visits" "$prompt" "$count"; then
        printf 'https service output:\n'
        cat "$work/output" || true
        exit 1
    fi
    wait "$service"
    service=
    printf 'missing chain: not_found\nmissing key: not_found\nother key: tls_invalid_identity\nstopped: invalid_handle\n' | diff -u - "$work/output"
    (start crowd "$files" "$((port + 1))" "$count") > "$work/output"
    printf '%s\nno trust: tls_untrusted\nstop: ok\ninvalid_handle\n' "$count" | diff -u - "$work/output"
    printf 'PASS: https %s clients inside the program of the server: %s\n' "$count" "$path"
done
printf 'https acceptance passed.\n'
