# Native Memory and Value Lifetime

© Orbis Elite, Inc.

## Scope and ownership

Native value profile 3 in Kelorin 0.13.0 supports bounded single-process programs.
Ordinary executables reserve a zero-initialized 64 MiB arena. The explicit
compiler profile reserves 512 MiB; application defaults are unchanged. Allocation rounds
up to 16-byte alignment with checked arithmetic and explicit exhaustion errors.
List pop, map removal and replacement do not reclaim storage by default.
Objects and superseded buffers remain charged until process exit, except for a
native watermark path: nested braces and `while` bodies that the emitter proves
non-escaping restore `Lkn_arena_used` at scope exit (or each loop iteration).
Escaping mutations, outer assignments of non-scalar values, early returns that
may carry arena values, and user calls disable that path. The arena limit
excludes code, static data, stacks and loader memory.

## Representation

| Value | Storage and behavior |
| --- | --- |
| Integer / boolean | Known expressions and local bindings may retain a machine word |
| Text / bytes | Immutable header and payload; text retains Unicode scalar length |
| List | Stable descriptor and growable array of pointers to value boxes |
| Map | Stable descriptor and ordered text-key/value-box entries |
| Result | Immutable state, boxed success payload or text error code/message |
| Unit | Shared static tagged value |
| Dynamic boundary | Immutable 16-byte box containing tag and payload |

Internal tags are unit 0, integer 1, boolean 2, text 3, bytes 4, list 5, map 6 and
result 7. Helpers, globals and collection elements use boxes; known local values
can remain unboxed until crossing a boundary. These numbers are not a public ABI
or persisted bytecode format. Type checks precede dynamic payload interpretation.
Source code cannot expose, free or perform arithmetic on raw addresses.

Aliases share collection descriptors through functions and globals. Cycles are
allowed and remain allocated. List/map/result equality compares identity rather
than recursive contents; text/bytes compare contents. Different runtime types
cannot be compared for equality, matching the VM. No tracing collector or
recursive destruction is implemented.

## Copies and transformations

`bytes_from_text` may share immutable storage. `bytes(list)` copies and validates
integer elements in 0 through 255. `bytes_to_list` creates independent mutable
storage. `bytes_to_text` validates and copies text, preserving the original byte
metadata. Overlong encodings, truncated sequences, invalid continuations,
surrogates, out-of-range scalars and NUL return `invalid_utf8`; empty input succeeds.
Text positions count Unicode scalars, not grapheme clusters. Byte slices may split
an encoded scalar because bytes are not text.

`map_keys` produces an insertion-order snapshot whose membership does not change
with later map mutations. `text_join` validates all text elements and measures
byte/scalar totals before allocating and copying one result. Its output is bounded
to 65,536 bytes, including separators.

## Limits and future lifetime work

Text/bytes have at most 65,536 payload bytes; collections at most 65,536 entries.
Allocation may fail before a live collection reaches its ceiling. Repeated boxing
and copying consume the arena. Missing keys, invalid indices, empty pops,
incompatible types and invalid result access fail with diagnostics and status 1.
Native runtime failures append `at module M, line L, column C` after the primary
message, using statement-level source sites (module index, never absolute paths).

Map lookup is linear and charges searched entries. Joining and key snapshots have
bounded linear work. The visit budget is not an instruction counter or deadline.
Native and VM accounting differ; tests do not claim identical exhaustion thresholds.

Native file descriptors now close deterministically in supported service paths.
Next work includes broader reclaiming for compiler-scale storage, optional
tracing for cycles, and richer diagnostic codes. This contract is not a general
ownership system, long-running service policy, formal memory-safety proof or
robotics/real-time guarantee.
