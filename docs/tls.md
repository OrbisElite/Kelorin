# TLS and HTTPS

© Orbis Elite, Inc.

This page is the contract for encrypted connections in the bytecode runtime and in
native output, and it records why they are built this way.

## Decision

Kelorin contains no cryptography and no TLS protocol code. It uses the TLS library of
the host, loads it when a program first needs it, and turns an open TCP connection into
an encrypted one. The existing socket functions then read, write, and close it.

| Host | Library, in this order | Versions | Client | Server |
| --- | --- | --- | --- | --- |
| Linux | Host TLS library, version 3, then version 1.1 | TLS 1.2, 1.3 | Yes | Yes |
| macOS with a packaged host TLS library | The same, from its fixed install locations | TLS 1.2, 1.3 | Yes | Yes |
| macOS without packages | System framework | **TLS 1.2 only** | Yes | **No** |
| Other hosts, or no library | None | | `tls_unavailable` | `tls_unavailable` |

**A Mac without additional packages speaks TLS 1.2 only and cannot be a TLS server.** The
only synchronous interface of its system framework refuses version 1.3. A server that
accepts nothing older than 1.3 cannot be reached from such a Mac.

Reasons:

- Loading at run time keeps programs independent. A program that does not use TLS contains
  no TLS code, and no program has a new link dependency. On a machine without a library,
  only the TLS functions fail, with an ordinary result.
- Host libraries receive security updates without rebuilding Kelorin programs.
- Upgrading a connected socket keeps one set of socket functions, so time limits,
  cancellation, and closing apply to TLS exactly as they do to TCP.

### Who decides about trust

On Linux the library checks the chain against the trust store that the distribution
configured for it, and reads the authorities of the host once in each process. On macOS the
system framework decides in every case, also when a packaged library speaks the protocol,
because packaged libraries carry a copy of the trust store that ignores the settings of the
machine. Chain building never fetches missing certificates from the network.

### Rejected options

| Option | Reason |
| --- | --- |
| Own TLS implementation | Not acceptable for security |
| Linking the library at build time | Every program would need it to start |
| The unversioned private TLS library of macOS | Loading it ends the process |
| Its versioned private copies | They differ between system versions and may disappear; not a public interface |
| The transfer library of macOS | It reports a cut connection as a normal end, and does not say which direction it waits for |
| The newer network framework of macOS | It owns the connection and calls back on other threads, which breaks the one-thread contract; it cannot take over an open socket |
| A server through the system framework | Its public interface takes a private key only from a keychain, and Kelorin does not write to keychains |
| Searching a library by its bare name on macOS | The loader also looks in the current directory, so a downloaded file could be loaded |
| A helper process | It moves plain text through another program and makes cancellation and truncation unreliable |

## Built-in functions

| Function | Contract | Result |
| --- | --- | --- |
| `tls_connect(handle, host, trust)` | Client handshake on a connected TCP handle | Protocol version, `TLSv1.2` or `TLSv1.3` |
| `tls_identity(listener, certificates, key)` | Give a listener its certificate chain and private key | `unit` |
| `tls_accept(handle)` | Server handshake on a connection from such a listener | Protocol version |
| `tls_finish(handle)` | Tell the peer that no more data follows | `unit` |

All arguments besides handles are text. `host` is the name or address that the
certificate must contain: 1 through 253 visible ASCII characters, not starting with a dot.
`trust` holds additional authorities as PEM certificates; empty text means only those of
the host. `certificates` starts with the certificate of the
server, followed by the intermediate ones. The key must not be encrypted.

Programs normally use the [`tls`, `http`, and `net` modules](standard-library.md), which
read these values from files.

After a successful handshake, `tcp_read` and `tcp_write` transfer plain values over the
encrypted connection, and `tcp_close` releases everything. The rules are:

- **Verification is always on.** The chain, the validity period, the purpose, and the host
  name are checked during the handshake, before any data of the program is sent. No option
  turns this off. Only names in the subject alternative names count.
- **No fallback.** Once a handshake has begun, a connection has asked for TLS and the
  library was not usable, or a connection came from a listener with an identity, the
  handle never carries plain text again. Reading or writing before the handshake is
  complete, or after it failed, returns `tls_unusable`.
- **The end is authenticated.** `tcp_read` returns empty bytes only after the peer announced
  the end. A connection that just stops returns `tls_truncated`.
- `tcp_close` alone sends no announcement, so the peer sees a truncated connection. Call
  `tls_finish` first after a complete exchange. It does not wait for the peer, and the
  handle can only be closed afterwards.
- TLS 1.2 is the minimum in both roles. Compression, renegotiation, and session resumption
  are off. Cipher selection otherwise follows the policy of the host; keys below 112 bits
  of strength are refused.

## Tasks, time limits, and cancellation

`tls_connect`, `tls_accept`, `tls_finish`, and reads and writes on encrypted connections
are waiting operations as defined in [tasks and timeouts](concurrency.md). They suspend
only their task, and wait for the direction that the protocol needs, which can be reading
during a write and the reverse. A deadline covers the handshake, all transfers, and the
closing announcement. Closing the handle from another task ends the wait with
`invalid_handle`.

After a handshake or write that ended with `cancelled`, `timed_out`, or an error, the
connection is unusable and must be closed. A read that timed out can be repeated. One task may read
while another writes, but two tasks must not read, or write, one connection at the
same time.

Calculations inside the library do not suspend. A handshake occupies the thread for a few
milliseconds, and a trust decision on macOS can take longer when its service is busy.

## Error codes

| Code | Meaning |
| --- | --- |
| `tls_untrusted` | Unknown authority, self-signed certificate, or missing intermediate certificate |
| `tls_wrong_host` | The certificate does not contain the host name or address |
| `tls_expired` | A certificate has expired or is not valid yet |
| `tls_invalid_certificate` | Rejected for another reason, such as a weak key or a wrong purpose |
| `tls_protocol` | No common version, a peer that does not speak TLS, damaged data, or a refusal by the peer |
| `tls_truncated` | The connection ended without an announcement, also during the handshake |
| `tls_unusable` | The session is not ready, has failed or finished, or has an unfinished write |
| `tls_unavailable` | The host has no usable library, or none that supports this role |
| `tls_no_identity` | `tls_accept` on a connection whose listener has no identity |
| `tls_invalid_identity` | The chain or key cannot be read, is too weak, or does not match |
| `tls_invalid_trust` | The trust text contains no usable certificate, or a damaged one |

`invalid_handle`, `invalid_address`, `timed_out`, `cancelled`, and `io_error` keep their
meaning. Codes and messages are the same in both runtimes. When a certificate has several
defects, the host library decides which one is reported.

## Choosing the library

The environment variable `KELORIN_TLS_LIBRARY` overrides the order above:

| Value | Effect |
| --- | --- |
| Not set or empty | Automatic |
| `system` | The library that belongs to the operating system: on macOS only the framework |
| An absolute directory | Only the version 3 or 1.1 library in that directory |
| `none` | No library |

Any other value, or a directory without a usable library, gives `tls_unavailable`; it never
falls back. Whoever controls this variable chooses code that the program runs, as with the
search path of the system loader. Packaged libraries on macOS usually belong to the user
who installed them. A service that runs with more rights than that user should set
`system` or a directory that only the administrator can change.

## Implementation

**Bytecode runtime.** `compiler/rust/host_tls.rs` contains every call into the host
libraries and all unsafe code for TLS. `compiler/rust/tls.rs` checks arguments, drives the
handshake, and maps failures to codes.

**Native output.** `compiler/selfhost/native_tls_host.kn` emits the loading of the library,
identities, and trust; `compiler/selfhost/native_tls.kn` emits sessions and transfers with the
same behavior. The code is part of a program only when it can reach a TLS function.
Session state lives in host memory, found through a table by descriptor. The collector neither follows nor frees it, and
nothing in it refers to a Kelorin value. A descriptor of 65,536 or more cannot use TLS.

**Stack.** Library calls run on the stack of the calling task. Measured on macOS 12, the
smallest complete task stack with which a native handshake and one request succeed is
36 KiB with a packaged library, 32 KiB with the framework, and 20 KiB when the library
decides about trust. It has not been measured on Linux. Every task stack reserves 128 KiB for host functions beyond its deepest chain
of calls. The TLS tests also run with a complete stack of 64 KiB, to show the margin.

**Memory.** Host memory of sessions is not part of the memory limit.

## Limits

- Revocation is not checked online. On macOS the system applies the information it already has.
- Clients cannot present a certificate, and servers do not ask for one.
- One identity for each listener. Calling `tls_identity` again replaces it for connections
  accepted afterwards, which is how a certificate is renewed without a restart.
- The key stays in memory as Kelorin text until it is collected, and is not overwritten.
- No protocol negotiation for later HTTP versions.
- Recent versions of the host library start with a message of about 1,500 bytes, because they
  offer a key exchange that resists quantum computers. A few servers and network devices
  reset such connections, which gives `io_error` or `timed_out`. Kelorin keeps the policy of
  the library; `KELORIN_TLS_LIBRARY` can select another one.
