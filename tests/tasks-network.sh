#!/bin/sh
# ==========================================================================
# KELORIN / Network waiting in tasks
#
# File     : tests/tasks-network.sh
# Purpose  : Check timeouts, cancellation, closing, fairness, and idle cost of
#            sockets and standard input in the bytecode runtime and native code.
# Contract : Loopback only. The same program must print the same text in both.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM

cat > "$work/network.kn" <<'KELORIN'
fn show(label, result) {
    if (result_is_ok(result)) { print(label + ": ok"); return 0; }
    print(label + ": " + result_code(result) + ": " + result_message(result)); return 0;
}
fn within(ms, operation, argument) {
    let previous = task_deadline(clock_monotonic_ms() + ms);
    let start = clock_monotonic_ms();
    let result = operation(argument);
    let passed = clock_monotonic_ms() - start;
    task_deadline(previous);
    if (!result_is_ok(result)) { assert(passed >= ms - 1); assert(passed < ms + 1000); }
    return result;
}
fn accept(listener) { return tcp_accept(listener); }
fn read(handle) { return tcp_read(handle, 100); }
fn input(size) { return stdin_read_bytes(size); }
fn text(result) { return result_value(bytes_to_text(result_value(result))); }
fn flood(handle) {
    var part = "0123456789abcdef"; while (length(part) < 65536) { part = part + part; }
    let data = bytes_from_text(part);
    while (true) { let sent = tcp_write(handle, data); if (!result_is_ok(sent)) { return sent; } }
    return 0;
}
fn late(pair) { sleep_ms(20); return tcp_write(pair[0], bytes_from_text(pair[1])); }
fn drain(handle) {
    var total = 0;
    while (true) {
        let part = tcp_read(handle, 50000); if (!result_is_ok(part)) { return -1; }
        if (length(result_value(part)) == 0) { return total; }
        total = total + length(result_value(part));
    }
    return 0;
}
fn send_all(handle) {
    var part = "0123456789abcdef"; while (length(part) < 3000000) { part = part + part; }
    let sent = tcp_write(handle, bytes_from_text(part)); tcp_close(handle);
    assert(result_is_ok(sent)); return length(part);
}
fn echo(handle) {
    while (true) {
        let part = tcp_read(handle, 10);
        if (!result_is_ok(part) || length(result_value(part)) == 0) { tcp_close(handle); return 0; }
        tcp_write(handle, result_value(part));
    }
    return 0;
}
fn talk(pair) {
    let handle = result_value(tcp_connect("127.0.0.1", pair[0])); var turn = 0;
    while (turn < 5) {
        assert(result_is_ok(tcp_write(handle, bytes_from_text("n" + to_text(pair[1]))))); sleep_ms(1);
        assert(text(tcp_read(handle, 10)) == "n" + to_text(pair[1])); turn = turn + 1;
    }
    tcp_close(handle); return pair[1];
}
fn serve(pair) {
    var index = 0; let open = [];
    while (index < pair[1]) { list_append(open, task_spawn(echo, result_value(tcp_accept(pair[0])))); index = index + 1; }
    index = 0; while (index < pair[1]) { task_join(open[index]); index = index + 1; }
    return index;
}
fn ticks(state) { var count = 0; while (!state["stop"]) { sleep_ms(2); count = count + 1; } return count; }
fn main() {
    var port = 20000 + clock_now_ms() % 20000; var made = tcp_listen(port);
    while (!result_is_ok(made)) { port = port + 1; made = tcp_listen(port); }
    let listener = result_value(made);
    show("accept", within(20, accept, listener));
    let client = result_value(tcp_connect("127.0.0.1", port)); let peer = result_value(tcp_accept(listener));
    show("read", within(20, read, peer));
    task_spawn(late, [client, "late"]); print(text(read(peer)));
    task_spawn(late, [client, "in time"]); print(text(within(5000, read, peer)));
    task_deadline(1); tcp_write(client, bytes_from_text("lost")); show("expired", read(peer)); task_deadline(0);
    show("write", within(50, flood, client));
    let reader = task_spawn(read, client); task_yield(); task_cancel(reader); show("cancelled", result_value(task_join(reader)));
    let second = task_spawn(read, client); let third = task_spawn(read, client); task_yield();
    show("close", tcp_close(client)); show("second", result_value(task_join(second))); show("third", result_value(task_join(third)));
    tcp_close(peer);

    let sender = result_value(tcp_connect("127.0.0.1", port)); let receiver = result_value(tcp_accept(listener));
    let state = map(); map_set(state, "stop", false);
    let ticker = task_spawn(ticks, state); let drained = task_spawn(drain, receiver); let sent = task_spawn(send_all, sender);
    print(result_value(task_join(drained)) == result_value(task_join(sent))); tcp_close(receiver);
    sleep_ms(20); map_set(state, "stop", true); print(result_value(task_join(ticker)) > 3);

    let server = task_spawn(serve, [listener, 60]); let clients = []; var index = 0; var sum = 0;
    while (index < 60) { list_append(clients, task_spawn(talk, [port, index])); index = index + 1; }
    index = 0; while (index < 60) { sum = sum + result_value(task_join(clients[index])); index = index + 1; }
    print(sum); print(result_value(task_join(server)));

    let blocked = task_spawn(accept, listener); task_yield(); tcp_close(listener); show("listener", result_value(task_join(blocked)));
    show("refused", tcp_connect("127.0.0.1", port));
    show("address", tcp_connect("127.0.0.1", 70000));
    show("stdin", within(20, input, 10)); print(text(input(3))); print(text(input(10))); print(length(result_value(input(10))));
}
KELORIN

cat > "$work/expected" <<'TEXT'
accept: timed_out: The TCP operation timed out.
read: timed_out: The TCP operation timed out.
late
in time
expired: timed_out: The TCP operation timed out.
write: timed_out: The TCP operation timed out.
cancelled: cancelled: The operation was cancelled.
close: ok
second: invalid_handle: The TCP handle is closed.
third: invalid_handle: The TCP handle is closed.
true
true
1770
60
listener: invalid_handle: The TCP handle is closed.
refused: connection_refused: The TCP connection was refused.
stdin: timed_out: The operation timed out.
abc
def
0
TEXT

# A connection accepted before the first task function blocks, one accepted later
# does not, and both can use the same descriptor. If a program mixed these up, a
# silent peer would stop it for good, so a watchdog ends the program.

cat > "$work/modes.kn" <<'KELORIN'
fn read(handle) { return tcp_read(handle, 10); }
fn silent(handle) {
    let ticks = [0]; let reader = task_spawn(read, handle); let ticker = task_spawn(tick, ticks);
    task_join(ticker); task_cancel(reader);
    let outcome = result_value(task_join(reader)); tcp_close(handle);
    return result_code(outcome) + " " + to_text(ticks[0]);
}
fn tick(ticks) { while (ticks[0] < 5) { sleep_ms(1); list_set(ticks, 0, ticks[0] + 1); } return 0; }
fn main() {
    var port = 20000 + clock_now_ms() % 20000; var made = tcp_listen(port);
    while (!result_is_ok(made)) { port = port + 1; made = tcp_listen(port); }
    let listener = result_value(made); let clients = []; var index = 0;
    while (index < 5) { list_append(clients, result_value(tcp_connect("127.0.0.1", port))); index = index + 1; }
    let early = result_value(tcp_accept(listener)); let kept = result_value(tcp_accept(listener));
    print("before tasks: " + silent(early));
    index = 0; while (index < 3) { print("after tasks: " + silent(result_value(tcp_accept(listener)))); index = index + 1; }
    print("kept: " + silent(kept));
    index = 0; while (index < 5) { tcp_close(clients[index]); index = index + 1; }
    let client = result_value(tcp_connect("127.0.0.1", port)); print("connected: " + silent(client));
    tcp_close(listener);
}
KELORIN

# An hour of waiting must cost nothing; two seconds show whether it does.

cat > "$work/idle.kn" <<'KELORIN'
fn wait(value) { return result_is_ok(task_wait()); }
fn rest(value) { sleep_ms(2000); return value; }
fn accept(listener) { return result_code(tcp_accept(listener)); }
fn main() {
    var port = 20000 + clock_now_ms() % 20000; var made = tcp_listen(port);
    while (!result_is_ok(made)) { port = port + 1; made = tcp_listen(port); }
    let waiting = task_spawn(wait, 0); let blocked = task_spawn(accept, result_value(made)); let slow = task_spawn(rest, 0);
    task_join(slow); task_cancel(blocked); task_wake(waiting);
    print(result_value(task_join(blocked))); print(result_value(task_join(waiting)));
}
KELORIN

run() {
    label=$1
    shift
    # The address message lists its range differently, so only its code counts.
    { sleep 2; printf abcdef; } | "$@" network | grep -v '^address: invalid_address: ' | diff -u "$work/expected" -
    printf 'PASS: %s waits for sockets and standard input\n' "$label"
    python3 - "$@" modes <<'PY'
import subprocess, sys
want = ["before tasks", "after tasks", "after tasks", "after tasks", "kept", "connected"]
result = subprocess.run(sys.argv[1:], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, timeout=60)
if result.returncode or result.stdout.decode() != "".join(name + ": cancelled 5\n" for name in want):
    sys.exit("status %d, output %r" % (result.returncode, result.stdout))
PY
    printf 'PASS: %s never blocks on a connection accepted earlier or later\n' "$label"
    python3 - "$@" idle <<'PY'
import resource, subprocess, sys
result = subprocess.run(sys.argv[1:], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE)
usage = resource.getrusage(resource.RUSAGE_CHILDREN)
spent = usage.ru_utime + usage.ru_stime
if result.returncode or result.stdout != b"cancelled\ntrue\n" or spent > 0.25:
    sys.exit("status %d, output %r, processor time %.3f s" % (result.returncode, result.stdout, spent))
PY
    printf 'PASS: %s uses no processor time while idle\n' "$label"
}
cat > "$work/bytecode" <<'SCRIPT'
#!/bin/sh
exec "$KELORIN_NETWORK_COMPILER" run "$(dirname -- "$0")/$1.kn"
SCRIPT
cat > "$work/native" <<'SCRIPT'
#!/bin/sh
exec "$(dirname -- "$0")/$1-native"
SCRIPT
cat > "$work/stressed" <<'SCRIPT'
#!/bin/sh
exec "$(dirname -- "$0")/$1-stressed"
SCRIPT
chmod +x "$work/bytecode" "$work/native" "$work/stressed"
KELORIN_NETWORK_COMPILER=$compiler
export KELORIN_NETWORK_COMPILER
run 'bytecode runtime' "$work/bytecode"
case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native network tasks require an x86-64 target host.\n'; exit 0 ;;
esac
for name in network modes idle; do
    "$compiler" native build "$work/$name.kn" -o "$work/$name-native" > /dev/null
    KELORIN_STRESS_COMPILER=$compiler "$root/tests/native-stress.sh" native build "$work/$name.kn" -o "$work/$name-stressed" > /dev/null
done
run 'native program' "$work/native"
run 'native stress program' "$work/stressed"
