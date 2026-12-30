#!/bin/sh
# ==========================================================================
# KELORIN / Collector under task switching
#
# File     : tests/tasks-collector.sh
# Purpose  : Keep values that only suspended tasks hold, and release the rest.
# Contract : Native programs run normally and in stress mode; a collector that
#            forgets suspended stacks must fail the same program.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM

# Every value below exists only in slots, operands, and registers of tasks that
# are suspended at different depths, in waits of every kind.

cat > "$work/switches.kn" <<'KELORIN'
fn next(state) {
    let value = (state["seed"] * 1103515245 + 12345) % 2147483648;
    map_set(state, "seed", value);
    return value / 65536;
}
fn pause(state) {
    let kind = next(state) % 6;
    if (kind == 0) { sleep_ms(0); }
    if (kind == 1) { sleep_ms(1); }
    if (kind == 2) { task_wake(task_current()); task_wait(); }
    if (kind > 2) { task_yield(); }
    return "." + to_text(kind);
}
fn grow(state, depth) {
    if (depth == 0) { return [pause(state) + "leaf", bytes_from_text("b" + pause(state))]; }
    let kept = ["k" + to_text(depth), result_ok([to_text(depth) + "r"]), result_error("c" + pause(state), "m" + pause(state))];
    let node = map();
    map_set(node, "left" + to_text(depth), grow(state, depth - 1));
    map_set(node, "text", "a" + to_text(depth) + pause(state) + to_text(next(state)));
    return [kept, node, [to_text(depth) + pause(state), grow(state, depth - 1)]];
}
fn digest(value) {
    let kind = type_of(value);
    if (kind == "text") { return length(value) * 31 + 7; }
    if (kind == "bytes") { return length(value) * 17 + value[0]; }
    if (kind == "result") {
        if (result_is_ok(value)) { return digest(result_value(value)) * 3; }
        return length(result_code(value)) * 100 + length(result_message(value));
    }
    var sum = 1; var index = 0;
    if (kind == "map") {
        let keys = map_keys(value);
        while (index < length(keys)) { sum = (sum * 33 + length(keys[index]) + digest(value[keys[index]])) % 1000003; index = index + 1; }
        return sum;
    }
    while (index < length(value)) { sum = (sum * 37 + digest(value[index])) % 1000003; index = index + 1; }
    return sum;
}
fn worker(seed) {
    let state = map(); map_set(state, "seed", seed);
    let tree = grow(state, 4);
    let child = task_spawn(leaf, ["inner" + to_text(seed), tree]);
    let before = digest(tree);
    let answer = result_value(task_join(child));
    assert(digest(tree) == before); assert(answer[1] == before);
    return [answer[0] + pause(state), before];
}
fn leaf(pair) { let copy = pair[0] + "!"; task_yield(); return [copy, digest(pair[1])]; }
fn main() {
    let tasks = []; var seed = 1;
    while (seed <= 12) { list_append(tasks, task_spawn(worker, seed)); seed = seed + 1; }
    seed = 0;
    while (seed < 12) {
        let result = result_value(task_join(tasks[seed]));
        print(result[0] + " " + to_text(result[1])); seed = seed + 1;
    }
}
KELORIN

"$compiler" run "$work/switches.kn" > "$work/expected"
[ "$(wc -l < "$work/expected")" -eq 12 ]
printf 'PASS: tasks keep their values in the bytecode runtime\n'

# A small ledger forces many collections. Results held by nobody are garbage.

cat > "$work/bounded.kn" <<'KELORIN'
fn make(count) { let list = []; var index = 0; while (index < count) { list_append(list, to_text(index) + "x"); index = index + 1; } task_yield(); return list; }
fn main() {
    let kept = task_spawn(make, 1000); var round = 0; var total = 0;
    while (round < 3000) { total = total + length(result_value(task_join(task_spawn(make, 200)))); round = round + 1; }
    print(total); print(result_value(task_join(kept))[999]);
}
KELORIN
printf '600000\n999x\n' > "$work/bounded"
KELORIN_MEMORY_LIMIT_MIB=8 "$compiler" run "$work/bounded.kn" | diff -u "$work/bounded" -
printf 'PASS: ended tasks release their values in the bytecode runtime\n'

case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native task collection requires an x86-64 target host.\n'; exit 0 ;;
esac

"$compiler" native build "$work/switches.kn" -o "$work/switches" > /dev/null
"$work/switches" | diff -u "$work/expected" -
printf 'PASS: native tasks keep their values\n'
"$compiler" native build "$work/bounded.kn" -o "$work/bounded-native" > /dev/null
KELORIN_MEMORY_LIMIT_MIB=8 "$work/bounded-native" | diff -u "$work/bounded" -
printf 'PASS: ended native tasks release their values\n'
KELORIN_STRESS_COMPILER=$compiler "$root/tests/native-stress.sh" native build "$work/switches.kn" -o "$work/stressed" > /dev/null
"$work/stressed" | diff -u "$work/expected" -
printf 'PASS: native tasks keep their values when every allocation collects\n'

# The same stress build without the scan of suspended stacks must not pass.

cat > "$work/forgetful" <<'SCRIPT'
#!/bin/sh
set -eu
"$KELORIN_REAL_COMPILER" "$@"
python3 - "$6" <<'EDIT' || exit 1
import sys
path = sys.argv[1]
text = open(path, encoding="utf-8").read()
wanted = "Lkn_collect_suspended:\n    cmpq 56(%rdi), %rbp\n    jae Lkn_collect_next\n"
assert text.count(wanted) == 1
open(path, "w", encoding="utf-8").write(text.replace(wanted, wanted.replace("jae", "jmp")))
EDIT
SCRIPT
chmod +x "$work/forgetful"
KELORIN_REAL_COMPILER=$compiler KELORIN_STRESS_COMPILER="$work/forgetful" \
    "$root/tests/native-stress.sh" native build "$work/switches.kn" -o "$work/broken" > /dev/null
if "$work/broken" > "$work/actual" 2> /dev/null && cmp -s "$work/expected" "$work/actual"; then
    printf 'The stress program does not notice missing roots.\n' >&2
    exit 1
fi
printf 'PASS: the stress program notices a collector without suspended stacks\n'
