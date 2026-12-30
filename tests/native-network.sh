#!/bin/sh
# ==========================================================================
# KELORIN / Native network and output selection
#
# File     : tests/native-network.sh
# Purpose  : Compare connection failures in both runtimes, and check that
#            unused functions are verified but not emitted.
# Contract : Uses loopback only.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native network checks require an x86-64 target host.\n'; exit 0 ;;
esac
work=$(mktemp -d)
server=
trap 'test -z "$server" || kill "$server" 2>/dev/null || :; rm -r "$work"' EXIT HUP INT TERM
port=$((46000 + $$ % 2000))
passed() { printf 'PASS: native network %s\n' "$1"; }

cat > "$work/server.kn" <<SOURCE
fn main() {
    let listener = result_value(tcp_listen($port));
    print(result_code(tcp_listen($port)));
    let peer = result_value(tcp_accept(listener));
    // The client has closed, so only the first write can still succeed.
    sleep_ms(200);
    var last = "";
    for (var turn = 0; turn < 5; turn = turn + 1) {
        let sent = tcp_write(peer, bytes_from_text("hello"));
        if (!result_is_ok(sent)) { last = result_code(sent); }
        sleep_ms(50);
    }
    print(last);
    tcp_close(peer);
    tcp_close(listener);
    print(result_code(tcp_connect("127.0.0.1", $port)));
}
SOURCE
cat > "$work/client.kn" <<SOURCE
fn main() {
    var link = tcp_connect("127.0.0.1", $port);
    for (var turn = 0; !result_is_ok(link) && turn < 100; turn = turn + 1) {
        sleep_ms(50);
        link = tcp_connect("127.0.0.1", $port);
    }
    tcp_close(result_value(link));
}
SOURCE
printf 'address_in_use\nio_error\nconnection_refused\n' > "$work/expected"
"$compiler" native build "$work/server.kn" -o "$work/server" > /dev/null
"$compiler" compile "$work/server.kn" -o "$work/server.kbc" > /dev/null
for runtime in native bytecode; do
    if [ "$runtime" = native ]; then "$work/server" > "$work/$runtime" 2>&1 & server=$!
    else "$compiler" execute "$work/server.kbc" > "$work/$runtime" 2>&1 & server=$!; fi
    "$compiler" run "$work/client.kn"
    wait "$server"
    server=
    cmp "$work/$runtime" "$work/expected"
    passed "disconnects and failure codes: $runtime"
done

cat > "$work/part.kn" <<'SOURCE'
export fn called() { return helper(); }
export fn stored() { return 2; }
export fn unused() { return other(); }
fn helper() { return 1; }
fn other() { return "only in unused code"; }
SOURCE
cat > "$work/select.kn" <<'SOURCE'
import "part.kn" as part;
let table = [part.stored, local];
fn local() { return 3; }
fn idle() { return idle(); }
fn main() { print(part.called() + table[0]() + table[1]()); }
SOURCE
"$compiler" native emit "$work/select.kn" -o "$work/select.s" > /dev/null
test "$(grep -c '^Lkn_function_[0-9]*:' "$work/select.s")" -eq 5
"$compiler" native build "$work/select.kn" -o "$work/select" > /dev/null
test "$("$work/select")" = 6
passed 'reachable functions only'
printf 'fn broken() { return missing(); }\n' >> "$work/select.kn"
if "$compiler" native check "$work/select.kn" > "$work/out" 2>&1; then exit 1; fi
grep -F "function is unavailable" "$work/out" > /dev/null
passed 'unused functions are still checked'
