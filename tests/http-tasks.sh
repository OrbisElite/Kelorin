#!/bin/sh
# ==========================================================================
# KELORIN / Concurrent HTTP acceptance
#
# File     : tests/http-tasks.sh
# Purpose  : Serve many connections while silent, slow, unread, and
#            disconnecting clients are present, in every execution path.
# Contract : Loopback only. The service ends normally after its last client.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
data="$root/tests/data/http-tasks"
work=$(mktemp -d)
service=
trap 'if [ -n "$service" ]; then kill "$service" 2>/dev/null || :; fi; rm -r "$work"' EXIT HUP INT TERM

"$compiler" format "$data/service.kn" --check
paths=bytecode
case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64)
        paths="bytecode native stressed"
        "$compiler" native build "$data/service.kn" -o "$work/native" > /dev/null
        KELORIN_STRESS_COMPILER=$compiler "$root/tests/native-stress.sh" native build "$data/service.kn" -o "$work/stressed" > /dev/null
        ;;
    *) printf 'SKIP: native HTTP services require an x86-64 target host.\n' ;;
esac
"$compiler" compile "$data/service.kn" -o "$work/bytecode" > /dev/null

start() {
    if [ "$path" = bytecode ]; then exec "$compiler" execute "$work/bytecode" -- "$@"; fi
    exec "$work/$path" "$@"
}

port=$((30000 + $$ % 6000 * 2))
for path in $paths; do
    printf 'Path: %s\n' "$path"
    # Stress mode collects constantly, which costs about 0.07 s per request.
    limit=600
    prompt=0.4
    if [ "$path" = stressed ]; then limit=4000; prompt=3; fi
    (start serve "$port" "$limit") > "$work/output" & service=$!
    python3 "$data/clients.py" "$port" "$limit" "$prompt"
    wait "$service"
    service=
    printf 'stopped: invalid_handle\n' | diff -u - "$work/output"
    (start client "$((port + 1))")
    port=$((port + 2))
done
printf 'Concurrent HTTP acceptance passed.\n'
