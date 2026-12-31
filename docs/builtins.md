# Built-in Functions

© Orbis Elite, Inc.

These functions are available in the global environment. They use normal call
syntax, may be passed as values, and the four core functions below each accept exactly one argument. Existing
programs that declare the same name in the global scope now encounter the normal
duplicate-binding error; rename those bindings when adopting this release.

| Function | Contract | Result |
| --- | --- | --- |
| `print(value)` | Write a value followed by a newline | `unit` |
| `length(value)` | Count text scalars, list items, map entries, or bytes | Integer |
| `type_of(value)` | Return the runtime type name | Text |
| `assert(condition)` | Require a boolean and fail execution if false | `unit` |

These functions convert between text and numbers:

| Function | Contract | Result |
| --- | --- | --- |
| `to_text(value)` | Write a number or boolean as text; text is returned unchanged | Text |
| `to_integer(text)` | Read an optional `-` followed by decimal digits | Result holding an integer |
| `to_float(text)` | Read a decimal number with an optional fraction and exponent | Result holding a float |
| `float(integer)` | Convert to the nearest float | Float |
| `float_truncate(float)` | Drop the fraction; fail outside the integer range | Integer |
| `float_sqrt(float)` | Square root; fail for negative input | Float |
| `float_bits(float)` | Return the IEEE 754 bit pattern | Integer |

`to_integer` does not trim spaces or accept `+`. Malformed text returns the error
code `invalid_integer`; a value outside the signed 64-bit range returns
`integer_range`. `to_float` uses `invalid_float` and `float_range` in the same way.
Other argument types are runtime errors. `library/math.kn` adds rounding, powers,
bounds, and constants.

For text, `length` counts Unicode scalar values, not bytes or displayed grapheme clusters.
A combining accent counts separately from its preceding letter. No normalization
is performed. Empty text has length zero.

`type_of` returns `unit`, `integer`, `float`, `boolean`, `text`, `function`, `module`, `list`, `map`, `result`, `bytes`, or `task`. Both built-in
and user-defined functions have type `function`. This is runtime inspection, not
a static type checker.

Failed assertions, invalid argument types, and incorrect argument counts produce
runtime errors with source coordinates. `check` reports a wrong argument count
for a known built-in but does not execute assertions. These functions are a
small initial library surface, not a complete standard library. Programs using
the new names require this runtime when their bytecode is executed. The current
data release uses bytecode format 4.

Thirteen additional collection and text functions are specified in
[Collections and Text](collections.md), alongside reusable `.kn` functions. The
[standard library](standard-library.md) reference covers every module.

Fifteen result, byte, and file built-ins are specified in
[Results, Bytes, and File Access](results-and-files.md). They bring the built-in
surface to 32 functions. Expected operation errors are explicit result values;
argument and resource errors remain runtime diagnostics.


## Native file and argument services in 0.13.0

The builtin inventory now contains 67 entries. `process_arguments()` returns a
fresh list excluding the executable name. `file_write_parts(path, parts)` publishes
the exact concatenation of text fragments to a new destination, bounded to 8 MiB.
`path_canonical(path)` resolves an existing path into a result containing canonical
text. Source and bytecode commands accept application arguments after `--`.

Host surface additions: `env_get`, bounded stdio byte reads/writes, `clock_now_ms`
(wall-clock Unix epoch milliseconds), `sleep_ms`, and TCP byte services
(`tcp_connect` / `tcp_listen` / `tcp_accept` / `tcp_read` / `tcp_write` / `tcp_close`).
Hosts are names or addresses. The four TLS functions, `tls_connect`, `tls_identity`,
`tls_accept`, and `tls_finish`, encrypt an open connection; see [TLS and HTTPS](tls.md).
They suspend only the task that calls them. The eight task functions and
`clock_monotonic_ms` are specified in [tasks and timeouts](concurrency.md).
See [results and files](results-and-files.md) and the `env`, `time`, `net`, and `http`
modules in the [standard library](standard-library.md).

Native profile 3 additionally implements regular-file reads and staged text/byte
writes. Native and VM read/write ceilings and failure contracts are not identical.
See [native file contracts](native-files.md) for exact behavior and errors, and
[native self-hosting](native-selfhosting.md) for the standalone `.kn` compiler.
