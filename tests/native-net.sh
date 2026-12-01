#!/bin/sh
# ==========================================================================
# KELORIN / Native host and TCP services
#
# File     : tests/native-net.sh
# Purpose  : Verify native env/stdio/time/TCP builtins against VM contracts.
# Contract : x86-64 hosts only; TCP uses IPv4 loopback addresses.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native net %s\n' "$1"; }

case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native net requires an x86-64 target host.\n'; exit 0 ;;
esac

KELORIN_NATIVE_PROBE=native-foundation
export KELORIN_NATIVE_PROBE

cat > "$work/env_time.kn" <<'SOURCE'
fn main() {
    let missing = env_get("KELORIN_MISSING_ENV_VAR_FOR_TEST");
    assert(!result_is_ok(missing));
    assert(result_code(missing) == "not_found");
    let present = env_get("KELORIN_NATIVE_PROBE");
    assert(result_is_ok(present));
    assert(result_value(present) == "native-foundation");
    let before = clock_now_ms();
    assert(result_is_ok(sleep_ms(5)));
    assert(clock_now_ms() >= before);
    assert(result_is_ok(stdout_write_bytes(bytes_from_text("native-host\n"))));
    assert(result_code(sleep_ms(-1)) == "invalid_duration");
}
SOURCE
"$compiler" native build "$work/env_time.kn" -o "$work/env_time" > /dev/null
"$work/env_time" > "$work/env_time.out"
grep -F 'native-host' "$work/env_time.out" > /dev/null
passed 'env_clock_sleep_stdio'

port=$((40000 + ($$ % 1000)))
cat > "$work/server.kn" <<SOURCE
fn main() {
    let listener = tcp_listen($port);
    assert(result_is_ok(listener));
    let server = result_value(listener);
    let client = tcp_accept(server);
    assert(result_is_ok(client));
    let conn = result_value(client);
    assert(result_is_ok(tcp_write(conn, bytes_from_text("pong"))));
    assert(result_is_ok(tcp_close(conn)));
    assert(result_is_ok(tcp_close(server)));
}
SOURCE
cat > "$work/client.kn" <<SOURCE
fn main() {
    let started = clock_now_ms();
    var connected = result_error("pending", "not yet");
    while (!result_is_ok(connected) && clock_now_ms() - started < 2000) {
        connected = tcp_connect("127.0.0.1", $port);
        if (!result_is_ok(connected)) { assert(result_is_ok(sleep_ms(20))); }
    }
    assert(result_is_ok(connected));
    let conn = result_value(connected);
    let data = tcp_read(conn, 64);
    assert(result_is_ok(data));
    assert(result_value(bytes_to_text(result_value(data))) == "pong");
    assert(result_is_ok(tcp_close(conn)));
    print("native-tcp-ok");
}
SOURCE
"$compiler" native build "$work/server.kn" -o "$work/server" > /dev/null
"$compiler" native build "$work/client.kn" -o "$work/client" > /dev/null
"$work/server" > "$work/server.out" &
server_pid=$!
set +e
"$work/client" > "$work/client.out"
client_status=$?
set -e
wait "$server_pid" || true
test "$client_status" -eq 0
grep -F 'native-tcp-ok' "$work/client.out" > /dev/null
passed 'tcp_loopback'

printf 'Native host/net acceptance passed (%s checks).\n' "$count"
