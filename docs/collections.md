# Collections and Text

© Orbis Elite, Inc.

Compiler 0.2.0 introduces list and map values, indexing, thirteen data built-ins,
and reusable algorithms written in Kelorin. The [standard library](standard-library.md)
reference covers every module and its limits. Source execution and saved-bytecode
execution use the same implementation.

## Lists and reference identity

```kn
let values = [10, 20, 30];
let alias = values;
list_set(alias, 0, 42);
assert(values[0] == 42);
list_append(values, 40);
assert(list_pop(values) == 40);
```

Lists contain arbitrary values, including other collections, functions, modules,
and themselves. Literal elements evaluate left to right. Empty lists use `[]`.
Trailing commas are not accepted. Indexing is zero-based and requires an integer
in `[0, length(list))`; negative indices never wrap. A literal contains at most
256 elements. Larger collections can be built with append operations.

`let` prevents rebinding the variable; it does not make the referenced collection
immutable. Passing, returning, exporting, or assigning a collection shares the
same object. Equality compares identity, not deep contents. Two separately
created empty lists are not equal. Self-references are allowed and remain bounded
by the memory limit. `print` uses `<list>` or `<map>` rather than
recursively traversing possibly cyclic values.

`value[index]` reads a list item, a text scalar, or a map entry. Postfix operations
compose: `catalog["values"][0]` and `functions[0]()` are valid. Assignment through
index syntax is not implemented; use the explicit mutation functions below.
A scalar read is copied as a value; a nested collection read shares its object.

## Built-in contracts

All functions use normal call evaluation. Wrong arity, wrong types, invalid
bounds, absent required keys, and resource limits fail with source diagnostics.
Mutation functions validate their arguments before changing logical contents.

| Function | Behavior | Result |
| --- | --- | --- |
| `list_append(list, value)` | Append one value, growing capacity when needed | unit |
| `list_pop(list)` | Remove the last item; an empty list fails | Removed value |
| `list_set(list, index, value)` | Replace an existing item; never extend gaps | unit |
| `map()` | Create an empty text-key map | New map |
| `map_set(map, key, value)` | Insert or replace one entry | unit |
| `map_get(map, key)` | Read a key; an absent key fails | Stored value |
| `map_has(map, key)` | Test whether a key exists | Boolean |
| `map_remove(map, key)` | Remove an entry if present | Boolean: removed |
| `map_keys(map)` | Snapshot keys in insertion order | New list of text |
| `text_slice(text, start, end)` | Slice Unicode scalars in `[start, end)` | New text |
| `text_contains(text, pattern)` | Exact substring match; empty pattern matches | Boolean |
| `text_split(text, separator)` | Non-overlapping exact split; preserve empty parts | New list of text |
| `text_join(list, separator)` | Join text items; other item types fail | New text |

`length` now accepts text, list, or map. It counts Unicode scalar values, list
items, or live map entries respectively. `type_of` adds `list` and `map`.
These built-ins are immutable names in each module scope. Existing global names
that collide must be renamed; the functions are not new reserved keywords.

## Map keys and deterministic order

Keys must be text, including empty or Unicode text. Matching uses exact UTF-8
bytes without normalization or case folding. Replacing an existing value does
not change key order. Removing and reinserting a key places it at the end.
A `map_keys` result is an independent outer list; changing that list does not
change the map. A missing read is distinct from an existing entry holding unit;
use `map_has` when absence is expected.

The runtime uses bucketed hashing with growth and a separate insertion-order
chain. Hashing is an implementation detail, not a public iteration-order source
or a cryptographic protection. Map equality compares reference identity.

## Unicode and text boundaries

Text indices and slice bounds count Unicode scalar values, not bytes or displayed
grapheme clusters. A combining accent counts separately. Slice bounds must be
integers satisfying `0 <= start <= end <= length(text)`. Empty slices, including
at the end, are valid. Out-of-range slices fail rather than clamp silently.
Text indexing returns exactly one scalar as text; indexing empty text fails.

Splitting requires a nonempty text separator. Leading, trailing, and repeated
separators produce empty elements. Splitting empty text produces `[""]`.
Matches do not overlap. Joining an empty list produces empty text. These APIs do
not normalize, case-fold, parse structured formats, or split grapheme clusters.

## Resource and memory policy

A list or map may hold at most 16,777,216 items/entries, and a text value at most
64 MiB of UTF-8. Applications have a 1 GiB default memory limit that can stop a
program before it reaches these ceilings. Embedded compiler requests keep 65,536
for both. Unreachable collections are reclaimed, including cycles. Map enumeration preserves
insertion order while removed-entry slots can be compacted. Shared immutable
text can be released when no longer referenced. The exact resource-exhaustion
point differs from the C reference. See `bootstrap-migration.md`.

Native built-ins perform bounded loops, but the VM instruction counter does not
charge each native iteration separately. These limits are not a hostile-code
sandbox. Collection cycles are not serialized:
bytecode stores the instructions that create runtime values.

## Library modules written in Kelorin

`library/collections.kn` also sorts, searches, and provides queues and sets; see the
[standard library](standard-library.md) reference. Its callback functions are:

- `copy_values(list)`: shallow copy of the outer list.
- `map_values(list, transform)`: apply a one-argument function to each item.
- `filter_values(list, predicate)`: retain items whose predicate returns true;
  the predicate result must be boolean.
- `fold_values(list, initial, combine)`: combine accumulator and item in order.

Each callback algorithm snapshots the outer list before invoking any callback.
Appending to or replacing items in the original list during a callback does not
change the sequence being traversed. Nested references remain shared. Empty fold
returns the initial accumulator. Empty map/filter return a new empty list.

`library/text.kn` searches, splits, trims, pads, and classifies text. Its `split`
matches `text_split` and also works in native programs. Empty prefixes and suffixes
match; an overlong prefix or suffix does not.
There is no automatic library search path yet: use relative imports.

These modules use assertions for input contract checks. Callback arity and return
requirements are enforced by normal runtime behavior. This remains fatal error
handling; structured recoverable errors are a subsequent work item.

## Example and verification

```sh
make test
./build/kelorin run examples/data/main.kn
```

Expected output:

```text
Kelorin, global, developers
2
```

The example imports the Kelorin text library, splits input, counts words in a map,
and preserves first-seen key order. Matching is case-sensitive. The data suite
covers success and failure cases, growth, Unicode, identity, source/bytecode
parity, and deterministic compilation. The library suite checks public algorithms
and callback mutation behavior. Native target acceptance is recorded separately.
