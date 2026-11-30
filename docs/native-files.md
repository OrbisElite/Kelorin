# Native Files and Process Arguments

© Orbis Elite, Inc.

## Scope

Distribution 0.13.0 adds bounded services to native value profile 3. The service
emitter is `compiler/selfhost/native_files.kn`. It emits direct target ABI calls;
there is no generated C source, VM interpreter or network service in native output.
OS file handles, loader, standard system library and filesystem semantics remain
external dependencies. The target layouts and error accessors are explicit for
Linux x86-64 and Intel macOS. Current execution verification is Linux only.

## Public operations

| Operation | Success | Boundary |
| --- | --- | --- |
| `file_read_text(path)` | Result containing text | Regular file, valid UTF-8, no NUL, at most 65,536 bytes |
| `file_read_bytes(path)` | Result containing bytes | Regular file, at most 65,536 bytes |
| `file_write_text(path, value)` | Result containing unit | Text payload, fresh destination |
| `file_write_bytes(path, value)` | Result containing unit | Byte payload, fresh destination |
| `file_write_parts(path, parts)` | Result containing unit | Text-only list, concatenation at most 8 MiB |
| `path_canonical(path)` | Result containing text | Existing path, resolved text at most 4,096 bytes |
| `process_arguments()` | Fresh list of text | Excludes executable name; at most 256 arguments |

Paths are nonempty text of at most 4,096 UTF-8 bytes. Actual filesystem component
and path ceilings can be lower. Arguments have at most 4,096 bytes each and 65,536
bytes in total; malformed UTF-8 is rejected. Each argument call returns an independent
list, so list mutation cannot change a later snapshot. Text indices count Unicode
scalars. Arguments and paths are not shell commands and are not shell-expanded.

## Reads and descriptor lifetime

The native reader opens without blocking on a FIFO, inspects the opened descriptor,
and rejects nonregular files. It checks size before reading, handles interrupted
and short reads, and checks the final length. Its bounded stack buffer is copied
into arena storage only after the descriptor has been closed. Length changes fail;
same-size concurrent edits are not detectable and no snapshot consistency is promised.
Symlinks are followed when reading. Canonicalization also follows filesystem links.

## Output publication

Every native writer validates the path and input shape before staging. Fragment
output validates every element and aggregate length before creating a file. It
concatenates exactly, without separators or implicit newlines. The compiler driver
adds its own newline to each assembly fragment.

The writer reserves a private sibling temporary file with restrictive permissions,
retries interrupted or short writes, synchronizes the file, closes it, creates a
hard link at the final destination without replacement, and removes the temporary
link. Existing regular files, directories and symlinks are preserved. Concurrent
writers can publish only one complete result. Hard-link support on the destination
filesystem is required; unsupported publication fails without a copy fallback.

If final publication succeeds but temporary removal fails, `cleanup_failed` reports
that the destination exists and a temporary link remains. Other failure paths attempt
cleanup but cannot guarantee it if the filesystem refuses removal. Process termination
or power loss may leave staging files. Parent-directory synchronization is not
performed, so crash durability of the final name is not promised. A successful sync
request is not a guarantee against hardware or filesystem failure.

## Error behavior

Recoverable operation errors use result codes including `not_found`, `already_exists`,
`permission_denied`, `invalid_path`, `not_regular`, `too_large`, `invalid_utf8`,
`io_error`, and `cleanup_failed`. Argument-count/type violations and excessive fragment
budgets are runtime failures, not success values. Invalid result access also fails.
Applications must inspect `result_is_ok` before requesting the payload. Error messages
are English; codes carry programmatic meaning. Native errors include statement-level source
locations.

## Bootstrap compatibility

The VM adds `process_arguments`, `file_write_parts`, and `path_canonical` to its builtin
inventory, now 35 entries. Source and saved-bytecode commands accept arguments after
`--`. Bytecode format remains 4, but old engines do not gain new builtins from that
header; use the matching updated runtime. Rebuild saved compiler generations.

```sh
./build/kelorin run program.kn -- first second
./build/kelorin execute program.kbc -- first second
```

Existing VM byte reads retain their 1 MiB ceiling; native byte reads are 64 KiB.
Existing VM text/byte writers retain create-new streaming semantics: a failure can
leave a partial new destination. The new VM fragment writer stages and publishes
without replacement. Native output writers all use staged publication. Error
categories and exhaustion thresholds are not guaranteed identical across runtimes.
Canonical path encoding/size failures can map to `invalid_path` on the VM and
`invalid_utf8` or a filesystem error on the native target.

## Acceptance

`tests/native-files.sh` covers 40 portable checks and six additional Linux fault
injection checks. It includes exact/excessive sizes and arguments, Unicode, malformed
text, FIFO/directory rejection, descriptor reuse under a lowered open-file ceiling,
existing symlinks, fragment validation, concurrent publication, argument snapshots,
source/bytecode/native agreement, interrupted/short I/O, sync/close/link failures and
post-publication cleanup failure. The temporary injection adapter is test-only and
is never part of a generated application. A passing Linux suite does not establish
Mac ABI execution or other platform support.
