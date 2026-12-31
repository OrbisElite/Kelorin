//! ==========================================================================
//! KELORIN / Builtin documentation
//!
//! File     : compiler/rust/builtin_docs.rs
//! Purpose  : Describe every builtin for completion, hover, and call help.
//! Contract : Same names, order, and arity as `runtime::BUILTINS`; a test
//!            fails when a builtin is added there without an entry here.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

pub struct BuiltinDoc {
    pub name: &'static str,
    pub parameters: &'static [&'static str],
    pub result: &'static str,
    pub summary: &'static str,
}

const fn entry(
    name: &'static str,
    parameters: &'static [&'static str],
    result: &'static str,
    summary: &'static str,
) -> BuiltinDoc {
    BuiltinDoc {
        name,
        parameters,
        result,
        summary,
    }
}

pub fn find(name: &str) -> Option<&'static BuiltinDoc> {
    BUILTIN_DOCS.iter().find(|item| item.name == name)
}

pub const BUILTIN_DOCS: [BuiltinDoc; 67] = [
    entry(
        "print",
        &["value"],
        "unit",
        "Write a value followed by a newline.",
    ),
    entry(
        "length",
        &["value"],
        "integer",
        "Count text scalars, list items, map entries, or bytes.",
    ),
    entry(
        "type_of",
        &["value"],
        "text",
        "Return the name of the runtime type.",
    ),
    entry(
        "assert",
        &["condition"],
        "unit",
        "Stop the program when the boolean condition is false.",
    ),
    entry(
        "list_append",
        &["list", "value"],
        "unit",
        "Add one value to the end of the list.",
    ),
    entry(
        "list_pop",
        &["list"],
        "value",
        "Remove and return the last item. An empty list is a runtime error.",
    ),
    entry(
        "list_set",
        &["list", "index", "value"],
        "unit",
        "Replace an existing item. The index must be inside the list.",
    ),
    entry(
        "map",
        &[],
        "map",
        "Create an empty map with text keys. `{}` creates the same value.",
    ),
    entry(
        "map_set",
        &["map", "key", "value"],
        "unit",
        "Insert or replace one entry. Replacing keeps the key's position.",
    ),
    entry(
        "map_get",
        &["map", "key"],
        "value",
        "Read the value stored under a key. An absent key is a runtime error.",
    ),
    entry(
        "map_has",
        &["map", "key"],
        "boolean",
        "Test whether a key exists.",
    ),
    entry(
        "map_remove",
        &["map", "key"],
        "boolean",
        "Remove an entry if present and return whether it was removed.",
    ),
    entry(
        "map_keys",
        &["map"],
        "list",
        "Return a new list of the keys in insertion order.",
    ),
    entry(
        "text_slice",
        &["text", "start", "end"],
        "text",
        "Copy the Unicode scalars from `start` up to, not including, `end`.",
    ),
    entry(
        "text_contains",
        &["text", "pattern"],
        "boolean",
        "Test for an exact substring. An empty pattern always matches.",
    ),
    entry(
        "text_split",
        &["text", "separator"],
        "list",
        "Split on every exact, nonempty separator and keep empty parts.",
    ),
    entry(
        "text_join",
        &["list", "separator"],
        "text",
        "Join a list of text items with a separator.",
    ),
    entry(
        "result_ok",
        &["value"],
        "result",
        "Create a success result that holds any value.",
    ),
    entry(
        "result_error",
        &["code", "message"],
        "result",
        "Create an error result from a nonempty code and a message.",
    ),
    entry(
        "result_is_ok",
        &["result"],
        "boolean",
        "Return true for success and false for an error.",
    ),
    entry(
        "result_value",
        &["result"],
        "value",
        "Read the value of a success result. An error result is a runtime error.",
    ),
    entry(
        "result_code",
        &["result"],
        "text",
        "Read the code of an error result. A success result is a runtime error.",
    ),
    entry(
        "result_message",
        &["result"],
        "text",
        "Read the message of an error result. A success result is a runtime error.",
    ),
    entry(
        "bytes",
        &["list"],
        "bytes",
        "Copy integers from 0 through 255 into an immutable byte buffer.",
    ),
    entry(
        "bytes_from_text",
        &["text"],
        "bytes",
        "Copy the UTF-8 encoding of the text.",
    ),
    entry(
        "bytes_to_text",
        &["bytes"],
        "result",
        "Decode UTF-8 without NUL. The result holds text or an error.",
    ),
    entry(
        "bytes_to_list",
        &["bytes"],
        "list",
        "Copy the byte values into a new list of integers.",
    ),
    entry(
        "bytes_slice",
        &["bytes", "start", "end"],
        "bytes",
        "Copy the bytes from `start` up to, not including, `end`.",
    ),
    entry(
        "file_read_bytes",
        &["path"],
        "result",
        "Read a file of at most 1 MiB. The result holds bytes or an error.",
    ),
    entry(
        "file_read_text",
        &["path"],
        "result",
        "Read UTF-8 text of at most 65,536 bytes. The result holds text or an error.",
    ),
    entry(
        "file_write_bytes",
        &["path", "bytes"],
        "result",
        "Write bytes to a new file. An existing file is never replaced.",
    ),
    entry(
        "file_write_text",
        &["path", "text"],
        "result",
        "Write text to a new file. An existing file is never replaced.",
    ),
    entry(
        "process_arguments",
        &[],
        "list",
        "Return the arguments given after `--` as a new list of text.",
    ),
    entry(
        "file_write_parts",
        &["path", "parts"],
        "result",
        "Write a list of text parts, at most 8 MiB in total, to a new file.",
    ),
    entry(
        "path_canonical",
        &["path"],
        "result",
        "Resolve an existing path. The result holds canonical text or an error.",
    ),
    entry(
        "env_get",
        &["name"],
        "result",
        "Read an environment variable. A missing name returns the error `not_found`.",
    ),
    entry(
        "stdin_read_bytes",
        &["maximum"],
        "result",
        "Read at most `maximum` bytes, up to 65,536, from standard input.",
    ),
    entry(
        "stdout_write_bytes",
        &["bytes"],
        "result",
        "Write bytes to standard output.",
    ),
    entry(
        "stderr_write_bytes",
        &["bytes"],
        "result",
        "Write bytes to standard error.",
    ),
    entry(
        "clock_now_ms",
        &[],
        "integer",
        "Return the wall-clock time in milliseconds since the Unix epoch.",
    ),
    entry(
        "sleep_ms",
        &["milliseconds"],
        "result",
        "Pause for up to 86,400,000 milliseconds.",
    ),
    entry(
        "tcp_connect",
        &["host", "port"],
        "result",
        "Open a TCP connection. The result holds a handle to pass to `tcp_close`.",
    ),
    entry(
        "tcp_listen",
        &["port"],
        "result",
        "Listen on a TCP port on all interfaces. The result holds a listener handle.",
    ),
    entry(
        "tcp_accept",
        &["listener"],
        "result",
        "Wait for one connection. The result holds a handle for the new stream.",
    ),
    entry(
        "tcp_read",
        &["handle", "maximum"],
        "result",
        "Read at most `maximum` bytes, up to 65,536. Empty bytes mean the stream ended.",
    ),
    entry(
        "tcp_write",
        &["handle", "bytes"],
        "result",
        "Write all bytes to a connected stream.",
    ),
    entry(
        "tcp_close",
        &["handle"],
        "result",
        "Close a stream or listener handle.",
    ),
    entry(
        "to_text",
        &["value"],
        "text",
        "Write a number or boolean as text. Text is returned unchanged.",
    ),
    entry(
        "to_integer",
        &["text"],
        "result",
        "Read an optional `-` and decimal digits. The result holds an integer or an error.",
    ),
    entry(
        "float",
        &["integer"],
        "float",
        "Convert an integer to the nearest float.",
    ),
    entry(
        "to_float",
        &["text"],
        "result",
        "Read a decimal number with an optional fraction and exponent. The result holds a float or an error.",
    ),
    entry(
        "float_truncate",
        &["float"],
        "integer",
        "Drop the fraction. A value outside the integer range is a runtime error.",
    ),
    entry(
        "float_sqrt",
        &["float"],
        "float",
        "Return the square root. A negative input is a runtime error.",
    ),
    entry(
        "float_bits",
        &["float"],
        "integer",
        "Return the IEEE 754 bit pattern.",
    ),
    entry(
        "task_spawn",
        &["function", "argument"],
        "task",
        "Start a call of a one-parameter function that runs beside the caller.",
    ),
    entry(
        "task_join",
        &["task"],
        "result",
        "Wait until a task ends. The result holds its return value.",
    ),
    entry(
        "task_yield",
        &[],
        "result",
        "Let the other ready tasks run first.",
    ),
    entry(
        "task_cancel",
        &["task"],
        "boolean",
        "Make the current or next waiting operation of a task return the code `cancelled`. False means that it had ended.",
    ),
    entry(
        "task_current",
        &[],
        "task",
        "Return the running task. The main program is a task too.",
    ),
    entry(
        "task_wait",
        &[],
        "result",
        "Wait until another task calls `task_wake` for this one.",
    ),
    entry(
        "task_wake",
        &["task"],
        "unit",
        "End the current or the next `task_wait` of a task.",
    ),
    entry(
        "task_deadline",
        &["moment"],
        "integer",
        "Make waiting operations of this task return `timed_out` from a `clock_monotonic_ms` moment on. Zero removes the deadline. The previous one is returned.",
    ),
    entry(
        "clock_monotonic_ms",
        &[],
        "integer",
        "Read milliseconds from a clock that never goes back. Only differences have a meaning.",
    ),
    entry(
        "tls_connect",
        &["handle", "host", "trust"],
        "result",
        "Encrypt a connected stream as a client and verify that the peer is `host`. `trust` holds additional authorities as PEM text and may be empty. The result holds the protocol version.",
    ),
    entry(
        "tls_identity",
        &["listener", "certificates", "key"],
        "result",
        "Give a listener its certificate chain and private key as PEM text. Its connections must then start with `tls_accept`.",
    ),
    entry(
        "tls_accept",
        &["handle"],
        "result",
        "Encrypt a connection from a listener with an identity. The result holds the protocol version.",
    ),
    entry(
        "tls_finish",
        &["handle"],
        "result",
        "Tell the peer of an encrypted connection that no more data follows. Only `tcp_close` may come next.",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_runtime_builtin_is_documented() {
        let documented = BUILTIN_DOCS.map(|item| (item.name, item.parameters.len()));
        assert_eq!(documented, crate::runtime::BUILTINS);
    }
}
