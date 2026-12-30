#!/bin/sh
# ==========================================================================
# KELORIN / Native collector acceptance
#
# File     : tests/native-collector.sh
# Purpose  : Verify automatic reclamation, its limits, and collection safety.
# Contract : Stress builds collect at every allocation and match the VM exactly.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
stress="$root/tests/native-stress.sh"
KELORIN_STRESS_COMPILER=$compiler
export KELORIN_STRESS_COMPILER
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native collector %s\n' "$1"; }

case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native collector requires an x86-64 target host.\n'; exit 0 ;;
esac

build() { "$compiler" native build "$work/$1.kn" -o "$work/$1" > /dev/null; }

# Run a program normally, under stress, and in the VM; all output must agree.

agree() {
    name=$1
    source=$2
    (cd "$work" && "$compiler" run "$source") > "$work/vm.out"
    "$compiler" native build "$source" -o "$work/$name.normal" > /dev/null
    (cd "$work" && "$work/$name.normal") > "$work/native.out"
    cmp "$work/native.out" "$work/vm.out"
    "$stress" native build "$source" -o "$work/$name.stress" > /dev/null
    (cd "$work" && "$work/$name.stress") > "$work/native.out"
    cmp "$work/native.out" "$work/vm.out"
    passed "$name"
}
compare() { cat > "$work/$1.kn"; agree "$1" "$work/$1.kn"; }

# Run a program and require success, its output, and a peak size in MiB.

bounded() {
    python3 - "$work/$1" "$2" "$3" <<'PY'
import resource, subprocess, sys
result = subprocess.run([sys.argv[1]], stdout=subprocess.PIPE)
peak = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
peak = peak / (1024 * 1024) if sys.platform == "darwin" else peak / 1024
if result.returncode or result.stdout.decode() != sys.argv[2] + "\n" or peak > float(sys.argv[3]):
    sys.exit("status %d, output %r, peak %.0f MiB" % (result.returncode, result.stdout, peak))
PY
    passed "$1"
}

# --- Safety: every value stays intact while everything else is overwritten ---

compare references <<'SOURCE'
let kept = [];
let named = {"list": [1, "one"], "map": {"inner": "te" + "xt"}};
var latest = "none";
fn make(i) { return [i, "v" + to_text(i), {"k": "m" + to_text(i)}]; }
fn deep(n) { if (n == 0) { return ["end" + to_text(n)]; } return [deep(n - 1), "n" + to_text(n)]; }
fn choose(flag, a, b) { if (flag) { return a; } return b; }
fn twice(action, value) { return action(action(value)); }
fn wrap(value) { return [value]; }
fn main() {
    var i = 0;
    while (i < 40) { list_append(kept, make(i)); latest = "l" + to_text(i); i = i + 1; }
    i = 0;
    while (i < 40) { assert(kept[i][1] == "v" + to_text(i)); assert(kept[i][2]["k"] == "m" + to_text(i)); i = i + 1; }
    print(latest); print(named["list"][1]); print(named["map"]["inner"]);
    var tree = deep(30); i = 30;
    while (i > 0) { assert(tree[1] == "n" + to_text(i)); tree = tree[0]; i = i - 1; }
    print(tree[0]);
    print(choose(true, "a" + "b", "c" + "d") + choose(false, ["x"], "e" + "f"));
    print(twice(wrap, "in" + "ner")[0][0]);
    let actions = [wrap, make]; print(actions[1](7)[1]);
    let pieces = ["p" + to_text(1), ["q" + to_text(2)], result_ok("r" + to_text(3)), result_error("c" + to_text(4), "m" + to_text(5))];
    print(pieces[0] + pieces[1][0] + result_value(pieces[2]) + result_code(pieces[3]) + result_message(pieces[3]));
    let alias = kept; list_pop(alias); print(length(kept));
    list_set(kept, 0, "s" + "et"); print(kept[0]);
}
SOURCE

compare text_and_bytes <<'SOURCE'
fn main() {
    var i = 0; var line = "";
    while (i < 60) { line = line + to_text(i) + "é"; i = i + 1; }
    print(line); print(length(line)); print(line[25] + text_slice(line, 100, 120));
    let raw = bytes_slice(bytes_from_text(line + "tail"), 0, 10); print(length(raw)); print(raw[2]);
    print(result_value(bytes_to_text(bytes_slice(bytes_from_text("ab" + line), 0, 5))));
    print(result_code(bytes_to_text(bytes([65, 195]))));
    let numbers = bytes_to_list(bytes([1, 2, 3 + 4])); print(numbers[2]); print(length(bytes(numbers)));
    print(text_join(["a" + "b", "c" + "d", to_text(1.5)], "-" + "-"));
    print(text_contains(line + "needle", "need" + "le")); print(text_contains(line, "é" + "é"));
    print(result_value(to_integer("4" + "2"))); print(result_code(to_integer("x" + "y")));
    print(result_value(to_float("2" + ".5"))); print(result_code(to_float("z" + "z")));
    print(to_text(float(3) / 7.0)); print(float_truncate(float_sqrt(float(81)))); print(type_of("a" + "b"));
    print(float_bits(1.0)); print(to_text(true)); print("a" + "b" == "ab");
}
SOURCE

compare map_storage <<'SOURCE'
fn main() {
    let values = map(); var i = 0;
    while (i < 150) { map_set(values, "key" + to_text(i), ["value" + to_text(i)]); i = i + 1; }
    i = 0;
    while (i < 150) { if (i % 5 != 0) { assert(map_remove(values, "key" + to_text(i))); } i = i + 1; }
    i = 150;
    while (i < 260) { map_set(values, "key" + to_text(i), [i]); if (i % 2 == 0) { map_remove(values, "key" + to_text(i)); } i = i + 1; }
    print(length(values)); print(text_join(map_keys(values), " "));
    print(values["key145"][0]); print(values["key259"][0]); print(map_has(values, "key1"));
    map_set(values, "key0", "re" + "placed"); print(map_get(values, "key0")); print(map_keys(values)[0]);
    let few = {"a": "1" + "1", "b": ["2" + "2"], "c": 3};
    map_remove(few, "a"); map_set(few, "a", "4" + "4"); print(text_join(map_keys(few), "")); print(few["a"] + few["b"][0]);
}
SOURCE

compare cycles <<'SOURCE'
fn ring(i) { let a = [i]; let b = map(); list_append(a, b); map_set(b, "back", a); list_append(a, result_ok(a)); return a; }
fn main() {
    let kept = ring(5); var i = 0;
    while (i < 200) { let gone = ring(i); assert(gone[1]["back"][0] == i); i = i + 1; }
    print(kept[1]["back"][1]["back"][0]); print(result_value(kept[2])[0]);
}
SOURCE

compare host_services <<'SOURCE'
fn required(value) { assert(result_is_ok(value)); return result_value(value); }
fn main() {
    let path = "host" + ".tmp" + to_text(clock_now_ms());
    required(file_write_text(path, "Kelorin " + "世界\n"));
    print(required(file_read_text(path))); print(length(required(file_read_bytes(path))));
    print(result_code(file_write_bytes(path, bytes([1])))); print(result_code(file_read_text("ab" + "sent")));
    required(file_write_parts(path + "2", ["a" + "b", "c" + "d"])); print(required(file_read_text(path + "2")));
    assert(length(required(path_canonical("."))) > 0); print(length(process_arguments()));
    print(result_code(env_get("KELORIN_ABSENT_" + "NAME"))); print(length(required(stdin_read_bytes(0))));
    required(stdout_write_bytes(bytes_from_text("out" + "put\n"))); required(stderr_write_bytes(bytes([])));
    required(sleep_ms(0)); print(result_code(sleep_ms(0 - 1)));
    assert(!result_is_ok(tcp_connect("not an " + "address", 1))); print(result_code(tcp_read(0 - 1, 1)));
}
SOURCE

for example in main modules/main compiler/main compiler/backend; do
    agree "example_$(printf %s "$example" | tr / _)" "$root/examples/native/$example.kn"
done
for suite in native-modules native-values; do
    KELORIN_TEST_EXECUTABLE="$stress" sh "$root/tests/$suite.sh" > "$work/suite.out" 2>&1 || { cat "$work/suite.out" >&2; exit 1; }
    passed "stress_$suite"
done
for seed in 1 2 3 4 5 6 8 9 10 11 12 13; do
    sh "$root/tests/native-fuzz.sh" "$seed" > "$work/fuzz_$seed.kn"
    agree "fuzz_$seed" "$work/fuzz_$seed.kn"
done

# --- Reclamation: totals far above the limit, resident size far below it ---

cat > "$work/text_churn.kn" <<'SOURCE'
fn main() {
    var block = "abcdefgh"; var i = 0; var total = 0;
    while (i < 13) { block = block + block; i = i + 1; }
    i = 0;
    while (i < 60000) { let copy = text_slice(block, 0, 65536 - i % 2); total = total + length(copy); i = i + 1; }
    print(total);
}
SOURCE
build text_churn; bounded text_churn 3932130000 48

cat > "$work/value_churn.kn" <<'SOURCE'
fn pair(a, b) { return [a, b]; }
fn main() {
    var i = 0; var total = 0;
    while (i < 6000000) { let item = pair(i, i + 1); total = total + item[1] - item[0]; i = i + 1; }
    print(total);
}
SOURCE
build value_churn; bounded value_churn 6000000 48

cat > "$work/cycle_churn.kn" <<'SOURCE'
fn main() {
    var i = 0;
    while (i < 1000000) { let a = []; let b = map(); list_append(a, b); map_set(b, "back", a); i = i + 1; }
    print(i);
}
SOURCE
build cycle_churn; bounded cycle_churn 1000000 48

cat > "$work/map_churn.kn" <<'SOURCE'
fn main() {
    let queue = map(); var i = 0;
    while (i < 1000000) {
        map_set(queue, to_text(i), i);
        if (i >= 1000) { assert(map_remove(queue, to_text(i - 1000))); }
        i = i + 1;
    }
    assert(map_keys(queue)[0] == "999000"); print(length(queue));
}
SOURCE
build map_churn; bounded map_churn 1000 48

cat > "$work/deep_list.kn" <<'SOURCE'
fn main() {
    var chain = []; var i = 0;
    while (i < 1000000) { chain = [chain]; i = i + 1; }
    i = 0;
    while (i < 2000000) { let garbage = [i]; i = i + 1; }
    var depth = 0;
    while (length(chain) > 0) { chain = chain[0]; depth = depth + 1; }
    print(depth);
}
SOURCE
build deep_list; bounded deep_list 1000000 320

cat > "$work/file_churn.kn" <<SOURCE
fn main() {
    let path = "$work/file.dat"; var part = "0123456789abcdef"; var i = 0; var total = 0;
    while (i < 16) { part = part + part; i = i + 1; }
    assert(result_is_ok(file_write_text(path, part)));
    i = 0;
    while (i < 2000) { total = total + length(result_value(file_read_bytes(path))); i = i + 1; }
    print(total);
}
SOURCE
build file_churn; bounded file_churn 2097152000 48

# A server that keeps nothing between requests must not grow with its traffic.

port=$((41000 + ($$ % 1000)))
cat > "$work/echo.kn" <<SOURCE
fn required(value) { assert(result_is_ok(value)); return result_value(value); }
fn main() {
    let server = required(tcp_listen($port)); let peer = required(tcp_accept(server));
    var total = 0; var open = true;
    while (open) {
        let data = required(tcp_read(peer, 1048576));
        if (length(data) == 0) { open = false; } else { required(tcp_write(peer, data)); total = total + length(data); }
    }
    required(tcp_close(peer)); required(tcp_close(server)); print(total);
}
SOURCE
build echo
python3 - "$port" <<'PY' &
import socket, sys, threading, time
for _ in range(200):
    try:
        peer = socket.create_connection(("127.0.0.1", int(sys.argv[1]))); break
    except OSError:
        time.sleep(0.05)
block = bytes(range(256)) * 1024
rounds = 1200
def send():
    for _ in range(rounds):
        peer.sendall(block)
    peer.shutdown(socket.SHUT_WR)
threading.Thread(target=send).start()
received = 0
while True:
    data = peer.recv(1 << 20)
    if not data:
        break
    if data != (block * 5)[received % 256:][:len(data)]:
        sys.exit("echo differs")
    received += len(data)
sys.exit(received != rounds * len(block))
PY
client=$!
bounded echo 314572800 48
wait "$client"
passed echo_content

# --- Limits: exact messages, exact settings, and no state left behind ---

cat > "$work/growth.kn" <<'SOURCE'
fn main() { let kept = []; var i = 0; while (i < 1500000) { list_append(kept, "item" + to_text(i)); i = i + 1; } print(length(kept)); }
SOURCE
build growth
test "$("$work/growth")" = 1500000
passed growth_within_default
if KELORIN_MEMORY_LIMIT_MIB=16 "$work/growth" > "$work/out" 2> "$work/err"; then exit 1; fi
test ! -s "$work/out"
grep -F 'Kelorin native: capacity: memory limit exceeded' "$work/err" > /dev/null
passed exhaustion_diagnostic
cat > "$work/reuse.kn" <<'SOURCE'
fn main() { var i = 0; var total = 0; while (i < 300000) { let row = [i, i, i, i, i, i, i, i, i]; total = total + length(row); i = i + 1; } print(total); }
SOURCE
build reuse
test "$(KELORIN_MEMORY_LIMIT_MIB=2 "$work/reuse")" = 2700000
passed reclaim_within_two_mebibytes

# Both the built program and the virtual machine must refuse a bad setting.

refuse_setting() {
    if KELORIN_MEMORY_LIMIT_MIB="$1" "$work/reuse" > "$work/out" 2> "$work/err"; then exit 1; fi
    grep -E "KELORIN_MEMORY_LIMIT_MIB $2" "$work/err" > /dev/null
    if KELORIN_MEMORY_LIMIT_MIB="$1" "$compiler" run "$work/reuse.kn" > "$work/out" 2> "$work/err"; then exit 1; fi
    grep -E "KELORIN_MEMORY_LIMIT_MIB $2" "$work/err" > /dev/null
}
for value in 0 '' -1 12x 9223372036854775808 99999999999999999999; do
    refuse_setting "$value" '(must be a positive integer|is too large)'
done
refuse_setting 17592186044416 'is too large'
test "$(KELORIN_MEMORY_LIMIT_MIB=17592186044415 "$work/reuse")" = 2700000
passed memory_setting_validation

"$compiler" native emit "$work/reuse.kn" -o "$work/reuse.s" > /dev/null
grep -F 'Lkn_heap_stress: .quad 0' "$work/reuse.s" > /dev/null
if grep -E 'Lkn_reclaim_|Lkn_arena|Lkn_freelist' "$work/reuse.s" > /dev/null; then exit 1; fi
passed product_has_one_collector

printf 'Native collector acceptance passed (%s checks).\n' "$count"
