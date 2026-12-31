# Results, Bytes, and File Access

© Orbis Elite, Inc.

Compiler 0.3.0 adds explicit result values, immutable bytes, fifteen built-ins,
and seven additional source-library functions. These APIs let a program handle
expected file or decoding failures without stopping. They do not introduce
exceptions or a general mechanism to catch every runtime diagnostic.

## Explicit results

```kn
let input = file_read_text("input.txt");
if (result_is_ok(input)) {
    print(result_value(input));
} else {
    print(result_code(input));
    print(result_message(input));
}
```

| Function | Contract |
| --- | --- |
| `result_ok(value)` | Create a success result containing any value |
| `result_error(code, message)` | Create an error result; both arguments are text and code is nonempty |
| `result_is_ok(result)` | Return true for success and false for error |
| `result_value(result)` | Read a success payload; applying it to an error is a runtime error |
| `result_code(result)` | Read the error code; applying it to success is a runtime error |
| `result_message(result)` | Read the error message; applying it to success is a runtime error |

Results have no mutable fields. A payload retains ordinary value semantics:
collections inside a result remain shared mutable references. Results compare by
identity, so two separately created success results need not compare equal even
when their payloads do. `type_of` returns `result`; `print` writes `<result>`.
Inspect payloads or codes explicitly rather than comparing result identities.

Argument arity/type errors, invalid indices, allocation limits, assertion failures,
and invalid result access remain fatal diagnostics. An explicit result represents
an operation's expected failure, not a sandbox or automatic exception recovery.
Ignoring a result is currently allowed; there is no static must-use checker.

## Immutable byte buffers

| Function | Contract |
| --- | --- |
| `bytes(list)` | Copy integers 0 through 255 into a new byte buffer |
| `bytes_from_text(text)` | Copy the exact UTF-8 encoding of text |
| `bytes_to_text(bytes)` | Return a result containing valid UTF-8 text without NUL, or an error |
| `bytes_to_list(bytes)` | Copy byte values into a list; the collection-size limit applies |
| `bytes_slice(bytes, start, end)` | Copy a byte interval with integer bounds `0 <= start <= end <= length` |

Byte buffers are immutable. `buffer[index]` returns an integer byte using a
zero-based index. Negative and out-of-range indices fail. `length` counts bytes;
`type_of` returns `bytes`; `print` writes `<bytes>`. Equality compares exact contents,
not object identity. Slices and conversions do not expose mutable storage.

Text APIs count Unicode scalars; byte APIs count bytes. A byte slice may cut a
UTF-8 sequence, which is allowed for binary data. Decoding that slice then returns
`invalid_utf8`. Embedded NUL is valid in bytes but cannot be represented by current
Kelorin text. Text and bytes share one size limit, so decoding never fails because
of size. Empty bytes decode successfully to empty text.

Buffers are capped at 64 MiB. List conversion is capped at 16,777,216 items by the
collection limit. Applications have a 1 GiB default memory limit, which
`KELORIN_MEMORY_LIMIT_MIB` replaces; it is not an RSS cap. Result envelopes retain arena identity;
immutable buffers use shared ownership. Unreachable values are reclaimed while
the program runs. There is no streaming buffer yet. See `bootstrap-migration.md`
for changed accounting and the standard-library close-error boundary.

## File operations

| Function | Success payload | Maximum transfer |
| --- | --- | --- |
| `file_read_bytes(path)` | Immutable bytes | 64 MiB |
| `file_read_text(path)` | Valid UTF-8 text without NUL | 64 MiB |
| `file_write_bytes(path, bytes)` | unit | Byte-buffer limit |
| `file_write_text(path, text)` | unit | Text limit |

Paths must be text; an empty path returns `invalid_path`. Relative paths use the
process working directory, not the source module's directory. Project commands
set that directory to the selected project. Direct `run` and `execute` retain the
caller's directory. Absolute file paths are accepted. File APIs are not restricted
to a project boundary and use the user's normal operating-system permissions.

Reads accept regular files only. On the POSIX branch, nonblocking open and regular
file checks avoid waiting on a named pipe. Reads follow symbolic links to regular
files. Size is checked before and after open, and the read count is validated.
A file changed during reading may return `io_error`. These checks do not provide
an atomic snapshot or detect every same-size content change. Native drive-based
path encoding, device behavior, and case aliases still need target acceptance.

Writes use exclusive creation. Existing files, directories, and symbolic-link
paths are never intentionally truncated or replaced. Parent directories must
already exist. Successful completion includes closing the stream, but does not
promise crash durability or a filesystem transaction. A failed write can leave a
partial newly created file. It is retained instead of deleting a path that another
process might have replaced. There is no overwrite, append, remove, streaming,
or atomic-replacement API in this release.

## Stable operation error codes

| Code | Meaning |
| --- | --- |
| `not_found` | Source or parent directory does not exist |
| `already_exists` | Exclusive creation encountered an existing destination |
| `permission_denied` | Host denied the operation |
| `invalid_path` | Empty path or a non-directory parent component |
| `not_regular` | Read target is not a regular file |
| `too_large` | Transfer limit exceeded |
| `invalid_utf8` | Text input is malformed UTF-8 or contains NUL |
| `io_error` | Other host failure, incomplete operation, or detected size change |

Messages are English descriptions. Inspect codes for program decisions rather
than parsing message text. Host error reporting can differ across platforms;
new platform support requires testing the mapping. Permission-denied and partial
write behavior are not claimed as fault-injected acceptance tests in this release.

## Source libraries implemented in .kn

`library/results.kn` provides:

- `map_result(result, transform)`: call a one-argument transform on success and
  wrap its value; preserve the original error result otherwise.
- `and_then(result, operation)`: call an operation on success; its return must
  itself be a result. Preserve the original error otherwise.
- `unwrap_or(result, fallback)`: return success payload or fallback. Arguments
  evaluate normally, so fallback is eagerly evaluated, not a lazy callback.

`library/files.kn` provides:

- `read_lines(path)`: read text and split on LF, preserving empty trailing lines;
  CR is not stripped and line endings are not normalized.
- `write_lines(path, lines)`: join text items with LF and exclusively create a
  file. No additional final newline is appended.
- `copy_file(source, destination)`: copy bounded binary content to a new file.
  A read error leaves the destination uncreated; a write error is returned.
- `read_text_or(path, fallback)`: use fallback text only for `not_found`; return
  permission, decoding, and other errors unchanged.

These functions compose public built-ins using actual Kelorin source. Read their
contracts before choosing failure recovery. New built-in names occupy global
module scope and can collide with older declarations; rename such declarations.
Bytecode remains format 4, but these APIs require runtime 0.3.0 or newer.


## Native file and argument services in 0.13.0

The builtin inventory now contains 67 entries. `process_arguments()` returns a
fresh list excluding the executable name. `file_write_parts(path, parts)` publishes
the exact concatenation of text fragments to a new destination, bounded to 64 MiB.
`path_canonical(path)` resolves an existing path into a result containing canonical
text. Source and bytecode commands accept application arguments after `--`.

Host environment, stdio, clock/sleep, and TCP byte builtins share the same
`result_ok` / `result_error` shape as file services (except `clock_now_ms`, which
returns an integer wall-clock timestamp). One stdin or TCP read returns at most
1 MiB; call it again for more. They wait in the running task only and can return
`timed_out` or `cancelled`; see [tasks and timeouts](concurrency.md). Writes accept a complete buffer. Thin wrappers live
in `library/env.kn` and `library/net.kn`; [TLS](tls.md) encrypts a connection. See the
[standard library](standard-library.md) for dates, HTTP, and other modules.

Native profile 3 additionally implements regular-file reads and staged text/byte
writes. Size ceilings are the same in both; some error codes still differ.
See [native file contracts](native-files.md) for exact behavior and errors, and
[native self-hosting](native-selfhosting.md) for the standalone `.kn` compiler.
