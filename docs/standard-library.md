# Standard Library

© Orbis Elite, Inc.

The modules in `library/` are written in Kelorin. Import them with a relative
path; there is no automatic library search path. Each example below is a complete
program for a file next to the `library` folder, and `tests/standard-library.sh`
runs every one of them through both bytecode compilers and native output.

| Module | Purpose |
| --- | --- |
| [collections](#collections) | Transform, search, and sort lists; queues and sets |
| [text](#text) | Search, split, change, and classify text |
| [json](#json) | Read and write JSON |
| [csv](#csv) | Read and write comma-separated values |
| [encoding](#encoding) | Base64, hexadecimal, percent encoding, query strings |
| [time](#time) | Clock, calendar dates, ISO 8601, durations |
| [path](#path) | Combine and take apart file paths |
| [random](#random) | Repeatable pseudorandom values |
| [task](#task) | Time limits, channels, and groups of tasks |
| [tls](#tls) | Encrypted connections |
| [http](#http) | HTTP and https client and server for many connections |
| [test](#test) | Checks with readable failures |
| [Smaller modules](#smaller-modules) | `files`, `results`, `math`, `env`, `net` |

## Errors

Failures that depend on input return a result: check `result_is_ok`, then use
`result_value`, or `result_code` and `result_message`. Decide by code; messages
can change. Misuse by the program, such as a wrong argument type, a negative
count, or an empty queue, is a fatal error with a source location.

## collections

Functions return new lists and keep their arguments unchanged. Nested values
remain shared.

| Function | Behavior |
| --- | --- |
| `copy_values(values)` | Shallow copy |
| `map_values(values, transform)` · `filter_values(values, predicate)` | Transform or select items |
| `map_with(values, transform, context)` · `filter_with(values, predicate, context)` | The same; the callback receives `(item, context)`. Native functions cannot capture variables, so pass them this way |
| `fold_values(values, initial, combine)` | Combine items from left to right |
| `slice_values(values, start, end)` | Items in `[start, end)`; invalid bounds are fatal |
| `concat_values(first, second)` · `reverse_values(values)` | Join or reverse |
| `range_values(start, end)` | Integers in `[start, end)` |
| `index_of(values, wanted)` · `find_index(values, predicate)` | First position, or -1 |
| `contains_value(values, wanted)` | Boolean |
| `find_value(values, predicate)` | Result; error `not_found` |
| `unique_values(values)` | First occurrence of each item, in order |
| `sort_values(values)` | Ascending copy of integers, floats, or texts |
| `sort_by(values, compare)` | Sort with a function returning a negative, zero, or positive integer |
| `compare_values(left, right)` | -1, 0, or 1; texts compare by Unicode scalar value |

Sorting is stable and takes O(n log n) comparisons. Searches never treat values of
different types as equal, and compare lists and maps by identity.

| Queue | Set of texts |
| --- | --- |
| `queue_new()` · `queue_size(queue)` | `set_new()` · `set_of(values)` · `set_size(set)` |
| `queue_push(queue, value)` | `set_add(set, value)` · `set_remove(set, value)` · `set_has(set, value)` |
| `queue_pop(queue)` · `queue_peek(queue)` | `set_values(set)`, in insertion order |
| An empty queue is a fatal error | `set_union` · `set_intersection` · `set_difference`, each `(first, second)` |

```kn
import "library/collections.kn" as collections;

fn by_age(left, right) { return left["age"] - right["age"]; }

fn main() {
    let people = [{"name": "Sari", "age": 41}, {"name": "Budi", "age": 29}, {"name": "Tono", "age": 41}];
    let sorted = collections.sort_by(people, by_age);
    for (var index = 0; index < length(sorted); index = index + 1) { print(sorted[index]["name"]); }
    let tags = collections.set_of(["new", "sale", "new"]);
    print(collections.set_size(tags));
}
```

```text
Budi
Sari
Tono
2
```

## text

Positions and widths count Unicode scalar values. Matching is exact, without
normalization. Case and character classes cover ASCII only.

| Function | Behavior |
| --- | --- |
| `split(value, separator)` | Split and keep empty parts; also works natively, unlike `text_split` |
| `split_nonempty(value, separator)` | Split and drop empty parts |
| `starts_with(value, prefix)` · `ends_with(value, suffix)` | Boolean; empty text matches |
| `index_of(value, pattern)` | First position, or -1 |
| `replace(value, pattern, replacement)` | Replace every non-overlapping match |
| `repeat(value, count)` | Repeat text |
| `trim(value)` · `trim_start(value)` · `trim_end(value)` | Remove spaces, tabs, CR, and LF |
| `upper(value)` · `lower(value)` | Change ASCII letters |
| `pad_start(value, width, fill)` · `pad_end(value, width, fill)` | Extend with a one-character fill |
| `lines(value)` | Split on LF or CRLF; a final line break adds no empty line |
| `characters(value)` | List of one-character texts; faster than indexing in a loop |
| `code_point(character)` · `from_code_point(value)` | Convert; the second returns a result with error `invalid_code_point` |
| `is_digit` · `is_letter` · `is_alphanumeric` · `is_space` | True when the text is nonempty and every character qualifies |

```kn
import "library/text.kn" as text;

fn main() {
    let parts = text.split("  id=7; name=Kelorin ", ";");
    for (var index = 0; index < length(parts); index = index + 1) { print(text.trim(parts[index])); }
    print(text.pad_start("42", 5, "0"));
    print(text.replace("a-b-c", "-", " · "));
}
```

```text
id=7
name=Kelorin
00042
a · b · c
```

## json

| Function | Behavior |
| --- | --- |
| `parse(text)` | Read one value; result |
| `stringify(value)` | Compact text of at most 64 MiB; result |
| `stringify_pretty(value, indent)` | One entry per line, indented by 1 to 16 spaces |
| `stringify_parts(value, indent)` | Up to 64 MiB as a list for `file_write_parts`; indent 0 is compact |
| `null()` · `is_null(value)` | The unit value stands for null |

- Objects become maps and arrays become lists. A number without a fraction or
  exponent is an integer; every other number is a float. `-0` is integer 0.
- A repeated key keeps its first position and its last value.
- Nesting is limited to 256 levels, which also stops cyclic values when writing.
- The parser accepts only standard JSON: no comments, trailing commas, or NaN.
- The escape for the NUL character is rejected, because Kelorin text cannot hold it.
- Reading written text gives equal data.

Parse errors end with `at line L, column C`. Codes: `unexpected_end`,
`unexpected_token`, `trailing_data`, `invalid_number`, `integer_range`,
`float_range`, `invalid_string`, `invalid_escape`, `invalid_surrogate`,
`nul_character`, `depth_limit`. Write codes: `unsupported_type`, `depth_limit`,
`too_large`.

```kn
import "library/json.kn" as json;

fn main() {
    let parsed = json.parse("{\"name\": \"Kelorin\", \"tags\": [\"fast\", null], \"ratio\": 2.5}");
    let value = result_value(parsed);
    map_set(value, "count", length(value["tags"]));
    print(result_value(json.stringify(value)));
    let broken = json.parse("[1,\n 2,]");
    print(result_code(broken));
    print(result_message(broken));
}
```

```text
{"name":"Kelorin","tags":["fast",null],"ratio":2.5,"count":2}
unexpected_token
Expected a JSON value at line 2, column 4.
```

## csv

| Function | Behavior |
| --- | --- |
| `parse(text)` | List of rows, each a list of texts; result |
| `parse_with(text, delimiter)` | Use another one-character ASCII delimiter |
| `records(rows)` | Use the first row as names and return a list of maps; result |
| `write(rows)` · `write_with(rows, delimiter)` | Text with CRLF line endings and quotes only where needed |

Reading accepts LF and CRLF, skips blank lines and a leading byte order mark, and
keeps spaces. Values stay texts; convert them with `to_integer` or `to_float`.
Cells to write may be texts, numbers, or booleans. Spreadsheet formulas in cells
are not neutralized. Codes: `unexpected_quote`, `unclosed_quote`,
`missing_header`, `duplicate_column`, `row_width`.

```kn
import "library/csv.kn" as csv;

fn main() {
    let rows = result_value(csv.parse("item,price\n\"Lamp, brass\",39\nPen,2\n"));
    let records = result_value(csv.records(rows));
    print(records[0]["item"]);
    let output = csv.write_with([["note", "a;b", 41]], ";");
    // Omit the CRLF that ends the row.
    print(text_slice(output, 0, length(output) - 2));
}
```

```text
Lamp, brass
note;"a;b";41
```

## encoding

| Function | Behavior |
| --- | --- |
| `base64_encode(bytes)` · `base64_decode(text)` | Standard alphabet with required padding |
| `base64url_encode(bytes)` · `base64url_decode(text)` | URL alphabet without padding |
| `hex_encode(bytes)` · `hex_decode(text)` | Lowercase output; either case is read |
| `percent_encode(text)` · `percent_decode(text)` | One URL component; `+` stays `+` |
| `query_encode(map)` | `name=value` pairs in map order, with spaces as `%20` |
| `query_pairs(text)` | List of `[name, value]` pairs; `+` means a space |
| `query_decode(text)` | Map; the last value of a repeated name wins |

Decoders return results and reject anything malformed, including unused base64
bits that are not zero. Codes: `invalid_base64`, `invalid_hex`, `invalid_escape`,
`invalid_utf8`.

```kn
import "library/encoding.kn" as encoding;

fn main() {
    print(encoding.base64_encode(bytes_from_text("Kelorin")));
    print(encoding.hex_encode(bytes([0, 171, 255])));
    print(encoding.query_encode({"q": "a b&c", "page": "2"}));
    print(result_value(encoding.query_decode("q=a+b%26c"))["q"]);
    print(result_code(encoding.base64_decode("S2V=sb3I")));
}
```

```text
S2Vsb3Jpbg==
00abff
q=a%20b%26c&page=2
a b&c
invalid_base64
```

## time

Instants are integer Unix milliseconds. Dates use the Gregorian calendar for years
0 through 9999 and a fixed offset from UTC in minutes. Named time zones, daylight
saving rules, and leap seconds are not supported.

| Function | Behavior |
| --- | --- |
| `now_ms()` · `sleep(ms)` | Wall clock, which can jump; pause the program |
| `second_ms` · `minute_ms` · `hour_ms` · `day_ms` | Durations in milliseconds |
| `is_leap_year(year)` · `days_in_month(year, month)` | Calendar facts |
| `day_of_week(year, month, day)` | 1 for Monday through 7 for Sunday |
| `date_time(year, month, day, hour, minute, second, millisecond, offset_minutes)` | Checked date map; result |
| `from_unix_ms(ms, offset_minutes)` · `to_unix_ms(date)` | Convert between instants and date maps; results |
| `format_iso(ms, offset_minutes)` | For example `2026-01-31T09:05:00.000+07:00`; result |
| `parse_iso(text)` · `parse_iso_fields(text)` | Read an instant or a date map; the offset or `Z` is required |
| `duration(days, hours, minutes, seconds)` | Milliseconds |
| `format_duration(ms)` · `parse_duration(text)` | For example `P1DT2H30M`; the second returns a result |

A date map has the keys `year`, `month`, `day`, `hour`, `minute`, `second`,
`millisecond`, `offset_minutes`, and `weekday`. Codes: `invalid_date`,
`out_of_range`, `invalid_format`, `invalid_duration`.

```kn
import "library/time.kn" as time;

fn main() {
    let start = result_value(time.parse_iso("2024-02-28T22:00:00+07:00"));
    let later = start + time.duration(1, 2, 0, 0);
    print(result_value(time.format_iso(later, 0)));
    let date = result_value(time.from_unix_ms(later, 420));
    print(date["day"]);
    print(date["weekday"]);
    print(time.format_duration(later - start));
    print(result_code(time.parse_iso("2023-02-29T00:00:00Z")));
}
```

```text
2024-02-29T17:00:00.000Z
1
5
P1DT2H
invalid_date
```

## path

Paths are text with `/` separators. Nothing here reads the file system; use
`path_canonical` to resolve symbolic links.

| Function | Behavior |
| --- | --- |
| `join(base, name)` · `join_all(parts)` | Combine; an absolute part replaces what came before |
| `join_inside(base, relative)` | Join an untrusted path; error `outside_base` when it leaves `base` |
| `normalise(path)` | Resolve `.`, `..`, and repeated separators |
| `is_absolute(path)` · `components(path)` | Inspect a path |
| `directory(path)` · `base_name(path)` | `a/b.txt` gives `a` and `b.txt` |
| `stem(path)` · `extension(path)` | `a/b.txt` gives `b` and `txt`; `.hidden` has no extension |

`join_inside` compares text only. A symbolic link inside the directory can still
lead elsewhere.

```kn
import "library/path.kn" as path;

fn main() {
    let file = path.join_all(["reports", "2026", "summary.csv"]);
    print(file);
    print(path.stem(file) + " / " + path.extension(file));
    print(path.normalise("reports/./2026/../2025"));
    print(result_code(path.join_inside("public", "../secrets.txt")));
}
```

```text
reports/2026/summary.csv
summary / csv
reports/2025
outside_base
```

## random

This generator is **not cryptographic**. Never use it for passwords, tokens, or
keys. Equal seeds give equal sequences in every execution path.

| Function | Behavior |
| --- | --- |
| `seeded(seed)` | Create a generator from an integer |
| `next_integer(generator, low, high)` | Uniform integer, both ends included; a span of at most 2^62 |
| `next_float(generator)` | At least 0.0 and below 1.0, with 53 random bits |
| `next_boolean(generator)` | Boolean |
| `choose(generator, values)` · `shuffled(generator, values)` | One item, or a shuffled copy |

There is no source of secure randomness. Seed with `time.now_ms()` when runs only
need to differ.

```kn
import "library/random.kn" as random;

fn main() {
    let generator = random.seeded(2026);
    let first = random.next_integer(generator, 1, 6);
    print(first >= 1 && first <= 6);
    print(random.next_integer(random.seeded(2026), 1, 6) == first);
    print(length(random.shuffled(generator, ["a", "b", "c"])));
}
```

```text
true
true
3
```

## task

Tasks let one program wait for many things at once. They share one thread, so they
do not make calculations faster. The built-in functions, the order of execution,
and the limits are described in [tasks and timeouts](concurrency.md).

| Function | Behavior |
| --- | --- |
| `within(ms, operation, argument)` | Call `operation(argument)`, which returns a result; its waits share the limit and then return `timed_out` |
| `join_within(ms, task)` | Wait for a task; it continues after a timeout |
| `limit_time(ms)` | Set the limit for the running task and return the previous deadline for `task_deadline` |
| `channel(capacity)` · `channel_size(channel)` | Queue of at most `capacity` values between tasks |
| `send(channel, value)` · `receive(channel)` | Wait for space or for a value; result |
| `try_send(channel, value)` · `try_receive(channel)` | The same without waiting; codes `channel_full` and `channel_empty` |
| `close(channel)` | Refuse new values; the remaining ones can still be received |
| `group()` · `start(group, operation, argument)` | Start tasks that belong together |
| `wait_all(group)` | Result with every return value, in starting order |
| `cancel_all(group)` | Cancel every task and wait until all have ended |

An inner time limit never extends an outer one. A limit does not interrupt a
calculation; it ends waiting operations. After `close`, sending and receiving
from an empty channel return `channel_closed`. A wait can also return `cancelled`.

```kn
import "library/task.kn" as tasks;

fn produce(channel) {
    for (var number = 1; number <= 3; number = number + 1) { tasks.send(channel, number); }
    tasks.close(channel);
}

fn slow(ms) { return sleep_ms(ms); }

fn main() {
    let channel = tasks.channel(1);
    task_spawn(produce, channel);
    var received = tasks.receive(channel);
    while (result_is_ok(received)) {
        print(result_value(received));
        received = tasks.receive(channel);
    }
    print(result_code(received));
    print(result_code(tasks.within(20, slow, 5000)));
}
```

```text
1
2
3
channel_closed
timed_out
```

## tls

A connection from this module is an ordinary handle: read and write with `net`. The
[TLS contract](tls.md) lists versions, error codes, and limits.

| Function | Behavior |
| --- | --- |
| `connect(host, port, trust_file)` · `connect_within(host, port, trust_file, ms)` | Connect and check the server; result with a handle. `trust_file` is a PEM file with further authorities, or empty |
| `secure(handle, host, trust_file)` | Continue an open connection with TLS; result with the version |
| `listen(port, certificate_file, key_file)` | Listen with a certificate chain and private key in PEM files; result with a listener |
| `handshake(handle)` · `handshake_within(handle, ms)` | Complete an accepted connection, in its own task; result with the version |
| `close(handle)` | Announce the end of the data and close |

Always end a complete exchange with `tls.close`. After `net.close` alone, the peer reports a
truncated connection.

```kn
import "library/tls.kn" as tls;

// Return the protocol version that a server chose, or why it cannot be trusted.

fn inspect(host, trust_file) {
    let connected = tls.connect_within(host, 443, trust_file, 10000);
    if (!result_is_ok(connected)) { return result_code(connected); }
    tls.close(result_value(connected));
    return "trusted";
}

fn main() {
    print(inspect("example.test", "missing.pem"));
    print(result_code(tls.listen(8443, "missing.pem", "missing.key")));
}
```

```text
not_found
not_found
```

## http

This module speaks HTTP/1.1. An `https` URL uses [TLS](tls.md): the certificate chain and
the host name are always checked, and a request never continues without encryption. An
`http` URL has **no encryption**: the network can read and change everything sent.

| Client | Behavior |
| --- | --- |
| `get(url)` · `post(url, content_type, body)` | Send a request; result with a response |
| `request(method, url, headers, body)` | `headers` maps names to texts; `body` is text or bytes |
| `request_with(method, url, headers, body, limits)` | The same with other limits |
| `parse_url(url)` | Map with `secure`, `host`, `port`, `authority`, `target`; result |
| `header(message, name, fallback)` · `body_text(message)` | Read a header in any case; decode the body as a result |
| `parse_request(bytes)` · `parse_response(bytes, method)` | Check a message without a connection |

| Server | Behavior |
| --- | --- |
| `listen(port)` | Listen on **every** network interface; result with a listener |
| `listen_tls(port, certificate_file, key_file)` | The same for https; see [tls](#tls) |
| `serve(listener, handler, context, count)` | Accept `count` connections, or run without end for 0; return after the last one ended |
| `serve_with(listener, handler, context, count, limits)` | The same with other limits |
| `response(status, content_type, body)` · `text_response(status, body)` · `json_response(status, body)` | Build a response; add to its `headers` map if needed |
| `router()` · `route(routes, method, path, handler, context)` | Build a route table; a path ending in `/*` matches by prefix |
| `dispatch` | Pass it to `serve` as the handler, with the table as context |
| `write_response(handle, response, include_body)` · `reason(status)` | For servers with their own accept loop |
| `default_limits()` | A new map with the limits below |

| Limit | Default | Meaning |
| --- | --- | --- |
| `head_bytes` · `header_count` · `body_bytes` | 16384 · 100 · 1048576 | Size of a message; a body may use at most 64 MiB |
| `connections` | 128 | Connections served at the same time, at most 9000; others wait in the host |
| `requests` | 1 | Requests on one connection; more than 1 keeps connections open |
| `handshake_ms` | 10000 | Server only: time for the TLS handshake |
| `idle_ms` | 5000 | Time until the first byte of a request |
| `head_ms` · `body_ms` | 10000 · 30000 | Time for the complete head, and then for the complete body |
| `write_ms` | 30000 | Time for the complete response |
| `request_ms` | 60000 | Client only: time for the whole exchange, with connecting and the handshake |
| `trust_file` | `""` | Client only: PEM file with authorities to accept besides those of the host |

A time limit of 0 removes it. Keys missing from the map keep their default.

A response has `status`, `reason`, `version`, `headers`, `fields`, and `body` as
bytes. Any status counts as success; check it yourself. A request has `method`,
`target`, `path`, `query`, `version`, `headers`, `fields`, and `body`. `headers`
uses lowercase names and joins repeats with a comma; `fields` keeps every line.

**Many connections.** Each connection is a task, so a silent or slow client delays
nobody else. A client that sends nothing is closed without a response; one that
stops in the middle of a request receives 408. The time limits cover a whole phase,
so sending one byte at a time does not extend them. All handlers share one thread: a
handler that calculates for a long time delays every connection, and should call
`task_yield()`. A handler has no time limit of its own; use `tasks.within`. A runtime
error in a handler ends the program.

Each connection needs a descriptor of the host. Raise `ulimit -n` when `connections`
comes near that limit. If descriptors run out, the server waits for a connection to
end and continues.

**https.** Pass a listener from `listen_tls` to `serve`. Each handshake runs in the task of
its connection. A client that fails it, or sends plain HTTP, is closed without a response.
To renew a certificate, call `tls_identity` on the open listener. For a server with a
private authority, clients set `trust_file`:

`http.request_with("GET", url, {}, "", {"trust_file": "authority.pem"})`

A response without a length ends with the connection. Over https, a connection that is cut
returns `tls_truncated`, never a shorter body.

**Stopping.** Close the listener from a handler or another task: `serve` returns
`invalid_handle` after the open connections have ended. Close it only while the
server waits for a connection, not when `connections` is reached. Cancelling the task
that serves also cancels the connections and returns `cancelled`; the listener stays
open.

**Hostile input.** The server answers malformed, ambiguous, or unsupported requests
itself, with 400, 408, 413, 431, 501, or 505. This covers missing or repeated `Host`
headers, conflicting lengths, bare LF, folded headers, and oversized messages.
Header names and values that contain line breaks are refused in both directions;
a handler that returns one causes status 500.

**Not supported.** Redirects, cookies, compression, reuse of connections by the
client, IPv6 addresses in URLs, and client certificates. The name `localhost` always means
127.0.0.1.

Client codes: the [TLS codes](tls.md#error-codes), `unsupported_scheme`, `invalid_url`,
`invalid_method`, `invalid_header`, `malformed_message`, `incomplete_message`,
`head_too_large`, `body_too_large`, `unsupported_encoding`, `timed_out`, `cancelled`,
and the TCP codes such as `connection_refused`, `invalid_address`, and `io_error`.

The example handles a request without a network. A complete service is in
[`examples/library/service.kn`](../examples/library/service.kn).

```kn
import "library/encoding.kn" as encoding;
import "library/http.kn" as http;

fn greet(request, greeting) {
    let query = encoding.query_decode(request["query"]);
    if (!result_is_ok(query) || !map_has(result_value(query), "name")) { return http.text_response(400, "Send a name."); }
    return http.text_response(200, greeting + ", " + result_value(query)["name"]);
}

fn main() {
    let routes = http.router();
    http.route(routes, "GET", "/greet", greet, "Hello");
    let message = "GET /greet?name=Kelorin HTTP/1.1\r\nHost: example\r\n\r\n";
    let request = http.parse_request(bytes_from_text(message));
    let response = http.dispatch(result_value(request), routes);
    print(response["status"]);
    print(response["body"]);
    print(result_code(http.get("ftp://example.test/")));
}
```

```text
200
Hello, Kelorin
unsupported_scheme
```

## test

Checks record failures, print them to standard error, and continue. `finish`
prints a summary and stops the program with an error status if any check failed.

| Function | Behavior |
| --- | --- |
| `suite(name)` · `finish(suite)` | Start and end a group |
| `is_true(suite, label, condition)` · `is_false(suite, label, condition)` | Check a boolean |
| `equal(suite, label, actual, expected)` · `not_equal(suite, label, actual, unwanted)` | Compare contents, including nested lists, maps, and results |
| `near(suite, label, actual, expected, tolerance)` | Compare floats |
| `is_ok(suite, label, value)` · `is_error(suite, label, value, code)` | Check a result |
| `same_value(left, right)` · `describe(value)` | Compare or describe values without a suite |

```kn
import "library/test.kn" as test;

fn main() {
    let suite = test.suite("prices");
    test.equal(suite, "total", [3 * 450, "USD"], [1350, "USD"]);
    test.near(suite, "ratio", 0.1 + 0.2, 0.3, 0.000001);
    test.is_error(suite, "number", to_integer("12x"), "invalid_integer");
    test.finish(suite);
}
```

```text
PASS: prices (3 checks)
```

## Smaller modules

- `files.kn`: `read_lines`, `write_lines`, `copy_file`, `read_text_or`; see
  [results and files](results-and-files.md).
- `results.kn`: `map_result`, `and_then`, `unwrap_or`; see
  [results and files](results-and-files.md).
- `math.kn`: `minimum`, `maximum`, `clamp`, `absolute`, `floor`, `ceiling`,
  `round`, `square_root`, `power`, `pi`, `e`.
- `env.kn`: `get`, `get_or`.
- `net.kn`: `connect`, `listen`, `accept`, `read`, `write`, `close` for TCP bytes, and
  `connect_within`, `accept_within`, `read_within`, `write_within` with a time limit
  in milliseconds as the last argument.
- `http_message.kn` supports `http.kn`; import `http.kn` instead.

## Limits

One text holds at most 64 MiB, and one list or map 16,777,216 items. JSON and CSV
documents therefore fit in one text of that size.

**Native program size.** Native output is limited to 1 MiB of assembly. Functions that
the program cannot reach are left out, so a program may import every module. When
all of its functions are used, a module adds roughly:

| Module | KB | Module | KB |
| --- | --- | --- | --- |
| `http`, with everything it imports | 459 | `encoding` | 90 |
| `json` | 190 | `test` | 85 |
| `time` | 149 | `csv` | 77 |
| `collections` | 98 | `path` | 43 |
| `text` | 96 | `random` | 33 |
| `tls` | 78 | `task` | 56 |

**Native memory.** Native programs reclaim unreachable values automatically, like the
bytecode runtime; see [native memory](native-memory.md). A client that disconnects
during a response gives an `io_error` result and does not end the server.
