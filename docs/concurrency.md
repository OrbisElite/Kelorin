# Tasks and Timeouts

© Orbis Elite, Inc.

A task is a function call that runs beside the rest of the program. While one task
waits for a socket, a timer, or another task, the others continue. This page is the
contract for both the bytecode runtime and native output.

## What tasks are, and what they are not

- All tasks share **one operating-system thread**. Two tasks never run at the same
  moment, and a program does not become faster by using more processor cores.
- A task keeps running until it waits, yields, or ends. Nothing interrupts it, so code
  between two waiting operations needs no locks. A long calculation delays every
  other task; call `task_yield()` inside it.
- Tasks share values. A list passed to a task is the same list.
- Without timers and input or output, the order of execution is always the same.
- A program that calls no task function runs exactly as it did before.

## Built-in functions

| Function | Contract | Result |
| --- | --- | --- |
| `task_spawn(function, argument)` | Start a call of a one-parameter function | Task |
| `task_join(task)` | Wait until the task ends | Result with its return value |
| `task_yield()` | Let the other ready tasks run first | Result with `unit` |
| `task_cancel(task)` | Ask a task to stop | Boolean: false when it had ended |
| `task_current()` | Return the running task | Task |
| `task_wait()` | Wait for `task_wake` | Result with `unit` |
| `task_wake(task)` | End the current or the next `task_wait` of a task | `unit` |
| `task_deadline(moment)` | Set the deadline of the running task; 0 removes it | The previous deadline |
| `clock_monotonic_ms()` | Milliseconds on a clock that never goes back | Integer |

`type_of` returns `task`. Two task values are equal when they are the same task. The
main program is a task too. Channels, groups, and timeout helpers are ordinary Kelorin
code in `library/task.kn` and `library/net.kn`; see the
[standard library](standard-library.md).

```kn
fn double(number) { sleep_ms(10); return number * 2; }

fn main() {
    let first = task_spawn(double, 4);
    let second = task_spawn(double, 5);
    print(result_value(task_join(first)) + result_value(task_join(second)));
}
```

## Order

`task_spawn` places the new task at the end of the ready queue and returns at once.
The running task leaves the processor only inside a waiting operation. The first task
in the ready queue runs next. Tasks that wait for the same event continue in the order
in which they started to wait, and timers that end together do so too.

Waiting operations are `task_join`, `task_wait`, `task_yield`, `sleep_ms`,
`tcp_connect`, `tcp_accept`, `tcp_read`, `tcp_write`, `stdin_read_bytes`, and the
[TLS functions](tls.md) `tls_connect`, `tls_accept`, and `tls_finish`. They
suspend only the task that calls them. A socket operation that succeeds at once
normally does not switch, but after 16 of them in a row the other ready tasks run
first, so one busy connection cannot hold the thread.

These still stop the whole program while they run: file operations, `print` and
writes to standard output or error, the name lookup of `tcp_connect`, and the
calculations of a TLS handshake. Numeric addresses need no lookup.

When every task waits, the program sleeps in the host until something happens. It
does not poll in a loop.

## Deadlines

A deadline is a moment on the `clock_monotonic_ms` clock. It belongs to one task, and
a new task starts without one. When the deadline passes, the current waiting
operation returns the error code `timed_out`, and so does each later operation that
would have to wait. Socket operations and `stdin_read_bytes` fail after the deadline
even when data is ready, so a peer that keeps sending cannot extend it. `task_yield`
ignores deadlines.

One deadline can cover any number of operations, for example a complete request.
`net.read_within` and similar functions cover one operation and then restore the
previous deadline. A write that times out may have sent part of its data. Close the
connection afterwards.

Timers have a resolution of one millisecond. An operation never ends before its
time, but it can end later when other tasks are busy.

## Cancellation

`task_cancel` makes the current waiting operation of a task return the error code
`cancelled`. When the task is not waiting, the next waiting operation does. This
happens **once** for each request: the task keeps control, can close its sockets, can
wait for its own children, and returns normally. A task that ignores the error
continues. A task that was cancelled before it started still runs, because it may own
a socket. Long calculations notice a request by checking the result of `task_yield`.

Cancelling a task does not cancel tasks it started, and does not close its sockets.

## Defined outcomes

| Situation | Outcome |
| --- | --- |
| `main` returns while tasks run | The program ends. Other tasks do not continue; join those that matter. |
| Runtime error or failed `assert` in a task | The program stops with that diagnostic and status 1, as anywhere else. |
| Joining a finished task, once or many times | The same return value each time |
| Several tasks join one task | Each receives the value |
| A task joins itself | Runtime error `a task cannot wait for itself` |
| Every task waits for another task | Runtime error `deadlock: every task is waiting for another task` |
| Closing a socket that another task waits on | That operation returns `invalid_handle` at once |
| `task_wake` for a task that is not in `task_wait` | Its next `task_wait` returns at once; several wakes count as one |
| `task_wake` or `task_cancel` for a finished task | No effect |

A runtime error is a defect in the program. It ends every task because the failed task
may have left shared values half changed. Report expected failures as results.

A deadlock is reported only when no task waits for a timer, a socket, or standard
input. Two tasks should not write to one connection at the same time, because parts of
large writes may mix.

## Limits

| Limit | Value | When exceeded |
| --- | --- | --- |
| Tasks that have not ended, including the main program | 10,000 | Runtime error `task limit exceeded` |
| Active calls in each task | 2,048 | The same runtime error as in the main program |
| Operands on the stack of each task, bytecode runtime | 8,192 | The same runtime error as in the main program |

The instruction and memory limits cover all tasks together. A finished task keeps only
its return value, and nothing once the program no longer refers to it.

The host limits open sockets for each process, often to 256 or 1,024. Raise that limit
(`ulimit -n`) for services with more connections.

## Implementation

The scheduler is the same in both runtimes: a ready queue, a list of tasks waiting for
sockets, an ordered list of timers, and one `poll` call when nothing is ready. While
tasks stay ready, sockets and timers are checked after at most 64 switches plus one
for each waiting socket, which keeps the cost of a switch constant. Sockets become
nonblocking only after a program has used a task function.

**Bytecode runtime** (`compiler/rust/tasks.rs`). Calls no longer use the host stack:
each task owns a list of call frames and a value stack, and a switch exchanges them.
The collector reads those of every task. `host_wait.rs` holds the calls that the host
library does not offer: `poll`, `socket`, and `connect`. Unsafe code is
allowed only there and in `host_tls.rs`, which calls the TLS library of the host.

**Native output** (`compiler/selfhost/native_tasks.kn`). Each task has its own machine
stack. The compiler knows the largest frame of a program, so it reserves room for 2,048
calls of that size plus 128 KiB for host functions. The call limit is therefore always
reached before the stack ends, and an unreadable area below it stops anything else.
Reserved pages take memory only when used. Up to 64 stacks, but at most 16 MiB of
them, are kept for new tasks; others return to the host as soon as a task ends. A
program that starts and ends more tasks than that at once pays for reserving stacks
again, about 0.01 ms for each task. Stacks are not part of the memory limit.

A switch saves the registers on the stack of the old task. The collector reads the
saved registers and stack of every task that has not ended, under the same rules as
the main stack; see [native memory](native-memory.md). It is part of the stress mode
in the tests.

**Compatibility.** The functions are ordinary built-in names, so bytecode format 4 and
its instructions are unchanged. Programs that define one of the new names at the top
level must rename it. The preserved reference in `bootstrap/` has no tasks and is not
changed.
