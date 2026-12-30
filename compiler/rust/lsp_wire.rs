//! ==========================================================================
//! KELORIN / Language server transport
//!
//! File     : compiler/rust/lsp_wire.rs
//! Purpose  : Frame messages and translate document identifiers to paths.
//! Contract : A malformed or oversized message is reported and skipped; it
//!            never ends the session or allocates the size it claims.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::json::Json;
use std::{
    io::{self, BufRead, Read, Write},
    path::{Path, PathBuf},
};

pub const PARSE_ERROR: i32 = -32700;
pub const INVALID_REQUEST: i32 = -32600;
pub const METHOD_NOT_FOUND: i32 = -32601;
pub const NOT_INITIALIZED: i32 = -32002;

/// Room for the 4 MiB source limit even when every character is escaped.
const BODY_LIMIT: usize = 32 * 1024 * 1024;
const HEADER_LINE_LIMIT: u64 = 8 * 1024;

pub enum Incoming {
    Message(Json),
    Rejected(i32, &'static str),
    End,
}

pub fn read_message(input: &mut impl BufRead) -> io::Result<Incoming> {
    let Some(length) = read_header(input)? else {
        return Ok(Incoming::End);
    };
    let Some(length) = length else {
        return Ok(Incoming::Rejected(
            INVALID_REQUEST,
            "missing or invalid Content-Length header",
        ));
    };
    if length > BODY_LIMIT {
        io::copy(&mut input.by_ref().take(length as u64), &mut io::sink())?;
        return Ok(Incoming::Rejected(
            INVALID_REQUEST,
            "message exceeds the size limit",
        ));
    }
    let mut body = Vec::new();
    input.by_ref().take(length as u64).read_to_end(&mut body)?;
    if body.len() < length {
        return Ok(Incoming::End);
    }
    let parsed = std::str::from_utf8(&body).ok().and_then(Json::parse);
    Ok(match parsed {
        Some(message) => Incoming::Message(message),
        None => Incoming::Rejected(PARSE_ERROR, "message is not valid JSON"),
    })
}

/// Read one header block. The outer `None` is the end of input; the inner one
/// is a block that does not say how long its body is.
fn read_header(input: &mut impl BufRead) -> io::Result<Option<Option<usize>>> {
    let mut length = None;
    loop {
        let mut line = Vec::new();
        let read = input
            .by_ref()
            .take(HEADER_LINE_LIMIT)
            .read_until(b'\n', &mut line)?;
        if read == 0 {
            return Ok(None);
        }
        let line = String::from_utf8_lossy(&line).to_ascii_lowercase();
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            return Ok(Some(length));
        }
        // After a damaged message the next header can follow leftover text on
        // the same line, so look for the name instead of requiring a prefix.
        if let Some(at) = line.rfind("content-length:") {
            length = line[at + "content-length:".len()..].trim().parse().ok();
        }
    }
}

pub fn write_message(output: &mut impl Write, body: &str) -> io::Result<()> {
    write!(output, "Content-Length: {}\r\n\r\n{}", body.len(), body)?;
    output.flush()
}

pub fn respond(output: &mut impl Write, id: &Json, result: Json) -> io::Result<()> {
    let message = Json::object([
        ("jsonrpc", Json::text("2.0")),
        ("id", id.clone()),
        ("result", result),
    ]);
    write_message(output, &message.encode())
}

pub fn respond_error(
    output: &mut impl Write,
    id: &Json,
    code: i32,
    message: &str,
) -> io::Result<()> {
    let error = Json::object([
        ("code", Json::Number(code.to_string())),
        ("message", Json::text(message)),
    ]);
    let message = Json::object([
        ("jsonrpc", Json::text("2.0")),
        ("id", id.clone()),
        ("error", error),
    ]);
    write_message(output, &message.encode())
}

/// Decode a `file:` identifier. Other schemes have no path on this machine.
pub fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let path = rest.strip_prefix("localhost").unwrap_or(rest);
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let escaped = path
            .get(at + 1..at + 3)
            .filter(|_| bytes[at] == b'%')
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        out.push(escaped.unwrap_or(bytes[at]));
        at += if escaped.is_some() { 3 } else { 1 };
    }
    let decoded = String::from_utf8(out).ok()?;
    // `/C:/work` names a drive, not a directory at the root.
    let drive = decoded.as_bytes().get(2) == Some(&b':');
    Some(PathBuf::from(if drive && cfg!(windows) {
        &decoded[1..]
    } else {
        &decoded
    }))
}

pub fn path_to_uri(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut uri = String::from(if text.starts_with('/') {
        "file://"
    } else {
        "file:///"
    });
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~:".contains(&byte) {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rejected(input: &mut impl BufRead) -> bool {
        matches!(read_message(input).unwrap(), Incoming::Rejected(..))
    }

    fn accepted(input: &mut impl BufRead) -> bool {
        matches!(read_message(input).unwrap(), Incoming::Message(_))
    }

    #[test]
    fn session_survives_damaged_messages() {
        let mut input: &[u8] = b"Content-Length: 3\r\n\r\n{x}\
            Content-Length: nine\r\n\r\n\
            Content-Type: a\r\n\r\n{}Content-Length: 2\r\n\r\n{}\
            content-length: 2\r\n\r\n\xff\xff\
            Content-Length: 2\r\n\r\n{}";
        assert!(rejected(&mut input));
        assert!(rejected(&mut input));
        assert!(rejected(&mut input));
        assert!(accepted(&mut input));
        assert!(rejected(&mut input));
        assert!(accepted(&mut input));
        assert!(matches!(read_message(&mut input).unwrap(), Incoming::End));
    }

    #[test]
    fn claimed_size_is_not_trusted() {
        let mut input: &[u8] = b"Content-Length: 99999999999\r\n\r\n{}";
        assert!(rejected(&mut input));
        let mut input: &[u8] = b"Content-Length: 50\r\n\r\n{}";
        assert!(matches!(read_message(&mut input).unwrap(), Incoming::End));
    }

    #[test]
    fn identifiers_and_paths_agree() {
        let path = Path::new("/tmp/ISMAN CORP/é#1.kn");
        let uri = path_to_uri(path);
        assert_eq!(uri, "file:///tmp/ISMAN%20CORP/%C3%A9%231.kn");
        assert_eq!(uri_to_path(&uri).unwrap(), path);
        assert_eq!(uri_to_path("file:///a%zz%").unwrap(), Path::new("/a%zz%"));
        assert_eq!(uri_to_path("untitled:Untitled-1"), None);
    }
}
