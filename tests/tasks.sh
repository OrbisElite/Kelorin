#!/bin/sh
# ==========================================================================
# KELORIN / Task semantics
#
# File     : tests/tasks.sh
# Purpose  : Compare order, waiting, cancellation, deadlines, failures, and
#            limits of tasks between the bytecode runtime and native output.
# Contract : KELORIN_TASKS_STRESS=1 collects at every native allocation.
#
# © Orbis Elite, Inc.
# ==========================================================================

suite=tasks
. "$(dirname -- "$0")/parity.sh"
if [ "${KELORIN_TASKS_STRESS:-0}" = 1 ]; then
    suite='tasks (stress)'
    KELORIN_STRESS_COMPILER=$compiler
    export KELORIN_STRESS_COMPILER
    compiler="$root/tests/native-stress.sh"
fi

accept order '
fn worker(name) {
    var turn = 0;
    while (turn < 3) { print(name + to_text(turn)); task_yield(); turn = turn + 1; }
    return name;
}
fn main() {
    let first = task_spawn(worker, "a");
    let second = task_spawn(worker, "b");
    print("main");
    let joined = task_join(first);
    print("joined " + result_value(joined));
    print("joined " + result_value(task_join(second)));
}' 'main\na0\nb0\na1\nb1\na2\nb2\njoined a\njoined b'

accept identity '
fn same(task) { return task_current() == task; }
fn give(value) { return value; }
fn main() {
    let mine = task_current();
    let other = task_spawn(give, [1, "two"]);
    print(type_of(other)); print(mine == task_current()); print(mine == other);
    let first = result_value(task_join(other)); let again = result_value(task_join(other));
    print(first == again); print(first[1]);
    print(result_value(task_join(task_spawn(same, mine))));
    print(type_of(result_value(task_join(task_spawn(give, other)))));
}' 'task\ntrue\nfalse\ntrue\ntwo\nfalse\ntask'

accept unused-yield '
fn main() {
    print(result_is_ok(task_yield())); print(task_deadline(0));
    let start = clock_monotonic_ms(); sleep_ms(20);
    let passed = clock_monotonic_ms() - start; print(passed >= 19 && passed < 2000);
}' 'true\n0\ntrue'

accept shared-values '
fn add(state) { let seen = state["count"]; map_set(state, "count", seen + 1); return seen; }
fn main() {
    let state = map(); map_set(state, "count", 0);
    let tasks = []; var index = 0;
    while (index < 50) { list_append(tasks, task_spawn(add, state)); index = index + 1; }
    var sum = 0; index = 0;
    while (index < 50) { sum = sum + result_value(task_join(tasks[index])); index = index + 1; }
    print(state["count"]); print(sum);
}' '50\n1225'

accept several-joiners '
fn slow(value) { task_yield(); task_yield(); return value; }
fn follow(pair) { let value = result_value(task_join(pair[0])); print(pair[1] + value); return value; }
fn main() {
    let source = task_spawn(slow, "!");
    let one = task_spawn(follow, [source, "one"]);
    let two = task_spawn(follow, [source, "two"]);
    let three = task_spawn(follow, [source, "three"]);
    task_join(three); task_join(two); task_join(one); print("end");
}' 'one!\ntwo!\nthree!\nend'

accept timers-in-order '
fn rest(pair) { sleep_ms(pair[0]); print(pair[1]); return pair[0]; }
fn main() {
    let start = clock_monotonic_ms();
    let tasks = [task_spawn(rest, [300, "last"]), task_spawn(rest, [150, "middle"]), task_spawn(rest, [20, "first"])];
    var index = 0; while (index < 3) { task_join(tasks[index]); index = index + 1; }
    let passed = clock_monotonic_ms() - start; print(passed >= 300 && passed < 440);
}' 'first\nmiddle\nlast\ntrue'

accept wake '
fn waiter(name) { let result = task_wait(); print(name + " " + to_text(result_is_ok(result))); return name; }
fn main() {
    let early = task_spawn(waiter, "early");
    task_wake(early); task_wake(early); task_join(early);
    let late = task_spawn(waiter, "late");
    task_yield(); print("wake"); task_wake(late); task_join(late); task_wake(late);
    task_wake(task_current()); print(result_is_ok(task_wait()));
}' 'early true\nwake\nlate true\ntrue'

accept cancellation '
fn code(result) { if (result_is_ok(result)) { return "ok"; } return result_code(result); }
fn cleanup(log) {
    list_append(log, code(task_wait())); list_append(log, code(sleep_ms(1)));
    return "cleaned";
}
fn stubborn(value) { return code(task_yield()) + code(task_yield()); }
fn parent(child) { return code(task_join(child)); }
fn sleeper(value) { return code(sleep_ms(60000)); }
fn main() {
    let log = []; let first = task_spawn(cleanup, log); task_yield();
    print(task_cancel(first)); print(result_value(task_join(first))); print(log[0] + " " + log[1]);
    print(task_cancel(first));
    let unstarted = task_spawn(stubborn, 0); print(task_cancel(unstarted)); print(result_value(task_join(unstarted)));
    let child = task_spawn(sleeper, 0); let waiting = task_spawn(parent, child); task_yield();
    task_cancel(waiting); print(result_value(task_join(waiting)));
    task_cancel(child); print(result_value(task_join(child)));
    task_cancel(task_current()); print(code(task_yield())); print(code(task_yield()));
}' 'true\ncleaned\ncancelled ok\nfalse\ntrue\ncancelledok\ncancelled\ncancelled\ncancelled\nok'

accept deadlines '
fn code(result) { if (result_is_ok(result)) { return "ok"; } return result_code(result) + ": " + result_message(result); }
fn slow(value) { sleep_ms(200); return value; }
fn ready(value) { return value; }
fn main() {
    let done = task_spawn(ready, 1); task_yield();
    let moment = clock_monotonic_ms() + 30; print(task_deadline(moment));
    let task = task_spawn(slow, 7);
    print(code(task_join(task))); print(code(task_wait())); print(code(sleep_ms(5)));
    print(code(task_yield())); print(code(task_join(done)));
    print(code(task_join(task_spawn(ready, 5))));
}' '0\ntimed_out: The operation timed out.\ntimed_out: The operation timed out.\ntimed_out: The operation timed out.\nok\nok\ntimed_out: The operation timed out.'

accept deadline-restored '
fn code(result) { if (result_is_ok(result)) { return "ok"; } return result_code(result); }
fn slow(value) { sleep_ms(60); return value; }
fn unlimited(value) { return task_deadline(0); }
fn main() {
    let task = task_spawn(slow, 7);
    let previous = task_deadline(clock_monotonic_ms() + 20);
    print(result_value(task_join(task_spawn(unlimited, 0)))); print(code(task_join(task)));
    print(task_deadline(previous) > 0); print(task_deadline(0));
    print(result_value(task_join(task)));
    task_deadline(clock_monotonic_ms() + 60000); print(code(sleep_ms(5)));
}' '0\ntimed_out\ntrue\n0\n7\nok'

accept main-ends-first '
fn never(value) { task_yield(); print("unreachable"); return value; }
fn main() { task_spawn(never, 1); task_yield(); print("done"); }' 'done'

accept deep-calls '
fn depth(count) { if (count == 0) { task_yield(); return 0; } return 1 + depth(count - 1); }
fn main() {
    let tasks = []; var index = 0;
    while (index < 8) { list_append(tasks, task_spawn(depth, 2000 + index)); index = index + 1; }
    var sum = 0; index = 0;
    while (index < 8) { sum = sum + result_value(task_join(tasks[index])); index = index + 1; }
    print(sum);
}' '16028'

accept many-tasks '
fn one(value) { return value; }
fn hold(value) { task_wait(); return value; }
fn main() {
    var index = 0; var sum = 0;
    while (index < 20000) { sum = sum + result_value(task_join(task_spawn(one, index))); index = index + 1; }
    let held = []; index = 0;
    while (index < 300) { list_append(held, task_spawn(hold, index)); index = index + 1; }
    task_yield(); index = 0;
    while (index < 300) { task_wake(held[index]); sum = sum + result_value(task_join(held[index])); index = index + 1; }
    print(sum);
}' '200034850'

accept fair-timers '
fn spin(state) { while (!state["stop"]) { task_yield(); } return 0; }
fn main() {
    let state = map(); map_set(state, "stop", false);
    let one = task_spawn(spin, state); let two = task_spawn(spin, state);
    print(result_is_ok(sleep_ms(20))); map_set(state, "stop", true); task_join(one); task_join(two); print("stopped");
}' 'true\nstopped'

fails failed-assert 'fn bad(value) { task_yield(); assert(value == 2); return 0; } fn main() { let task = task_spawn(bad, 1); sleep_ms(1000); print("no"); }' 'assertion failed' 'assertion failed'
fails error-in-task 'fn bad(value) { return 1 / value; } fn main() { let task = task_spawn(bad, 0); task_join(task); }' 'division by zero' 'division by zero'
fails self-join 'fn main() { task_join(task_current()); }' 'a task cannot wait for itself' 'a task cannot wait for itself'
fails deadlock 'fn wait(value) { return task_wait(); } fn main() { let task = task_spawn(wait, 0); task_join(task); }' 'deadlock: every task is waiting' 'deadlock: every task is waiting'
fails deadlock-cycle 'fn follow(box) { return task_join(box[0]); } fn main() { let one = []; let two = []; let first = task_spawn(follow, one); let second = task_spawn(follow, two); list_append(one, second); list_append(two, first); task_join(first); }' 'deadlock: every task is waiting' 'deadlock: every task is waiting'
fails lonely-wait 'fn main() { task_wait(); }' 'deadlock: every task is waiting' 'deadlock: every task is waiting'
fails task-limit 'fn one(value) { return value; } fn main() { var index = 0; while (index < 10000) { task_spawn(one, index); index = index + 1; } }' 'task limit exceeded' 'task limit exceeded'
fails depth-in-task 'fn down(count) { return 1 + down(count + 1); } fn main() { task_join(task_spawn(down, 0)); }' 'call depth limit exceeded' 'call limit exceeded'
fails wide-frames 'fn down(count) { var a = [count, [count, [count, [count, [count]]]]]; var b = a; var c = b; var d = c; var e = d; var f = e; var g = f; var h = g; return [a, [b, [c, [d, [e, [f, [g, down(count + 1)]]]]]]]; } fn main() { task_join(task_spawn(down, 0)); }' 'operand stack limit exceeded' 'call limit exceeded'
fails wrong-arity 'fn two(a, b) { return a; } fn main() { task_spawn(two, 1); }' 'expects 2 arguments, got 1' 'argument count does not match'
fails not-a-function 'fn main() { task_spawn(1, 1); }' 'requires a function' 'requires a function'
fails not-a-task 'fn main() { task_join(1); }' 'requires a task' 'task operands'
fails negative-deadline 'fn main() { task_deadline(-1); }' 'must not be negative' 'must not be negative'
fails step-limit-shared 'fn spin(value) { while (true) { task_yield(); } return value; } fn main() { let task = task_spawn(spin, 0); assert(false); }' 'assertion failed' 'assertion failed'

printf 'PASS: %s cases of %s\n' "$count" "$suite"
