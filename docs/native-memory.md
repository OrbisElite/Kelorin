# Native Memory and Value Lifetime

© Orbis Elite, Inc.

## Scope

Native programs reclaim memory automatically. A collector inside each executable
finds the values a program can still reach and reuses the storage of all others,
including values that refer to each other in cycles. Programs need no annotations,
and leaving a block, replacing a binding or removing an entry is enough to make a
value reclaimable once nothing else refers to it.

| Output | Memory limit | Visits | Flag |
| --- | --- | --- | --- |
| Ordinary | 1 GiB, or `KELORIN_MEMORY_LIMIT_MIB` | Unlimited, or `KELORIN_STEP_LIMIT` | (default) |
| Service | Same as ordinary | Same as ordinary | `--service` |
| Compiler | 1 GiB, fixed | 100,000,000, fixed | `--compiler` |

A service differs from an ordinary program only in how much assembly it may
contain. Compiler executables ignore both variables, so the environment cannot
change what they accept or produce.

## The limit

The limit counts the 32 KiB blocks in use, so it includes unused space inside a
block and garbage that has not been collected yet. A request that does not fit
starts a collection first. The program stops with `memory limit exceeded` only
when the request still does not fit, or when less than 1/64 of the limit is free
afterwards. Without that margin a nearly full program would collect again for
almost every request.

The limit excludes code, static data, stacks, the collector's tables and the host
libraries. The tables add about 1.6% of the heap in use. The native limit and the
VM limit share a name and a default, but they count different things: a program
close to the limit can finish on one and stop on the other.

At startup a program reserves address space for four times its limit and falls
back to smaller reservations when the host refuses. Reserved pages use no memory
until they are touched. If a host allows less address space than the limit itself,
the smaller size becomes the limit. Blocks that become free are reused; they are
not returned to the host while the program runs, so resident size follows the
largest heap so far.

## Heap layout

| Object | Storage |
| --- | --- |
| Up to 16 KiB | A cell in a block that holds one size; sizes step by at most 25% above 128 bytes |
| Above 16 KiB | A run of whole adjacent blocks |
| Value box, list, map, result, task | Blocks of their own, so the block tells the collector what a cell contains |

Allocation takes the next cell from a run of free cells. When a run ends, the next
one is found in a map with one bit for every 16 bytes. Objects never move, and an
address stays valid for as long as the object is reachable.

## Collection

A collection starts inside an allocation, when the program has handed out as much
storage as was in use after the previous collection, and at least 4 MiB (128 MiB
for compiler executables). It runs in three steps:

1. Read the machine stack, the saved registers and the global bindings, and the same
   for every suspended [task](concurrency.md).
2. Follow every value reached from them. Pending lists and maps form a chain
   through the objects themselves, so nesting depth uses neither stack nor memory.
3. Free every block and cell that was not reached.

The stack mixes pointers with ordinary integers, and the collector does not know
which is which. A stack word counts as a reference when it points into an
allocated object, at its start or anywhere inside. This check happens before the
word is followed, so an arbitrary integer is never dereferenced. Globals and heap
objects have known layouts and are read exactly.

Two consequences follow:

- An integer that happens to equal a heap address can keep an unused object, and
  everything it refers to, for as long as that integer stays on the stack.
- The program stops while a collection runs. The pause grows with the amount of
  live data and with the size of the heap. There is no pause guarantee, and native
  output is not suitable for real-time deadlines.

There are no finalizers. Close TCP handles explicitly; file services close theirs
before they return.

## Representation

| Value | Storage and behavior |
| --- | --- |
| Integer / boolean / float | Known expressions and local bindings may retain a machine word |
| Text / bytes | Immutable header and payload; text retains Unicode scalar length |
| List | Stable descriptor and growable array of pointers to value boxes |
| Map | Stable descriptor, ordered text-key/value-box entries, and a hash index above eight entries |
| Result | Immutable state, boxed success payload or text error code/message |
| Task | Record with the saved stack position, state and return value; its stack lies outside the heap |
| Unit | Shared static tagged value |
| Dynamic boundary | Immutable 16-byte box containing tag and payload |

Internal tags are unit 0, integer 1, boolean 2, text 3, bytes 4, list 5, map 6,
result 7, function 8, float 9 and task 10. Helpers, globals and collection elements use
boxes; known local values can remain unboxed until crossing a boundary. These
numbers are not a public ABI or persisted bytecode format. Type checks precede
dynamic payload interpretation. Source code cannot expose, free or perform
arithmetic on raw addresses.

Aliases share collection descriptors through functions and globals. List, map and
result equality compares identity rather than recursive contents; text and bytes
compare contents. Different runtime types cannot be compared for equality,
matching the VM.

## Copies and transformations

`bytes_from_text` and `bytes_to_text` may share immutable storage; decoding still
validates every byte. `bytes(list)` copies and validates integer elements in 0
through 255. `bytes_to_list` creates independent mutable storage. Overlong
encodings, truncated sequences, invalid continuations, surrogates, out-of-range
scalars and NUL return `invalid_utf8`; empty input succeeds. Text positions count
Unicode scalars, not grapheme clusters. Byte slices may split an encoded scalar
because bytes are not text.

`map_keys` produces an insertion-order snapshot whose membership does not change
with later map mutations. `text_join` validates all text elements and measures
byte/scalar totals before allocating and copying one result.

## Limits and cost

Text and bytes hold at most 67,108,864 bytes (64 MiB), and lists and maps at most
16,777,216 entries, in both the VM and native output. The memory limit can stop a
program earlier: a map with 16,777,216 entries does not fit in the default limit.

| Operation | Cost |
| --- | --- |
| Text length; map lookup, insertion and removal | Constant on average |
| Text index and the start of a slice, ASCII text | Constant |
| The same for text with other characters | Linear in the position |
| `a + b`, `text_slice`, `bytes_slice` | Linear in the size of the copy |

Repeated `text = text + piece` copies the whole text each time. Collect the pieces
in a list and call `text_join` once when building large text.

Missing keys, invalid indices, empty pops, incompatible types and invalid result
access fail with diagnostics and status 1. Native runtime failures append
`at module M, line L, column C` after the primary message, using statement-level
source sites (module index, never absolute paths).

The visit budget is not an instruction counter or deadline, and native and VM
accounting differ.

## Evidence

`tests/native-collector.sh` builds programs in a stress mode that collects at every
allocation and overwrites whatever was freed, then compares their output with the
VM. It also runs programs that allocate several GiB in total while checking their
peak resident size. `tests/tasks-collector.sh` does the same while tasks switch, and
proves that a collector which skips suspended stacks fails. The stress mode exists only in assembly text patched by the
tests. These checks are evidence, not a formal memory-safety proof.
