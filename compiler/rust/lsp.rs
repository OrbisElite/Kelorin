//! ==========================================================================
//! KELORIN / Language server (minimal)
//!
//! File     : compiler/rust/lsp.rs
//! Purpose  : Speak a minimal LSP subset over stdio for local diagnostics.
//! Contract : Offline only; reuses compiler frontend diagnostics.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{frontend, program::Diagnostic};
use std::{
    collections::HashMap,
    env, fs,
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
};

fn read_message(stdin: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut content_length = None;
    loop {
        let mut line = String::new();
        let read = stdin.read_line(&mut line)?;
        if read == 0 {
            return Ok(None);
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        let lower = trimmed.to_ascii_lowercase();
        if let Some(value) = lower.strip_prefix("content-length:") {
            content_length = Some(
                value
                    .trim()
                    .parse::<usize>()
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
            );
        }
    }
    let length = content_length.ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "missing Content-Length header")
    })?;
    let mut body = vec![0u8; length];
    stdin.read_exact(&mut body)?;
    String::from_utf8(body)
        .map(Some)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

fn write_message(stdout: &mut impl Write, body: &str) -> io::Result<()> {
    write!(stdout, "Content-Length: {}\r\n\r\n{}", body.len(), body)?;
    stdout.flush()
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn field<'a>(body: &'a str, key: &str) -> Option<&'a str> {
    let pattern = format!("\"{key}\"");
    let start = body.find(&pattern)?;
    let after = &body[start + pattern.len()..];
    let after = after.trim_start_matches(|c: char| c.is_whitespace() || c == ':');
    if let Some(rest) = after.strip_prefix('"') {
        let mut escaped = false;
        for (i, ch) in rest.char_indices() {
            if escaped {
                escaped = false;
                continue;
            }
            if ch == '\\' {
                escaped = true;
                continue;
            }
            if ch == '"' {
                return Some(&rest[..i]);
            }
        }
        None
    } else {
        let end = after
            .find(|c: char| c == ',' || c == '}' || c == ']' || c.is_whitespace())
            .unwrap_or(after.len());
        Some(&after[..end])
    }
}

fn uri_to_path(uri: &str) -> PathBuf {
    if let Some(path) = uri.strip_prefix("file://") {
        PathBuf::from(path)
    } else {
        PathBuf::from(uri)
    }
}

fn publish_diagnostics(
    stdout: &mut impl Write,
    uri: &str,
    diagnostics: &[Diagnostic],
) -> io::Result<()> {
    let mut items = String::from("[");
    for (i, diagnostic) in diagnostics.iter().enumerate() {
        if i > 0 {
            items.push(',');
        }
        let line = diagnostic.line.saturating_sub(1);
        let character = diagnostic.column.saturating_sub(1);
        items.push_str(&format!(
            "{{\"range\":{{\"start\":{{\"line\":{line},\"character\":{character}}},\"end\":{{\"line\":{line},\"character\":{character}}}}},\"severity\":1,\"source\":\"kelorin\",\"message\":{}}}",
            json_string(&diagnostic.message)
        ));
    }
    items.push(']');
    let body = format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/publishDiagnostics\",\"params\":{{\"uri\":{},\"diagnostics\":{items}}}}}",
        json_string(uri)
    );
    write_message(stdout, &body)
}

fn diagnose(display: &Path, text: &str) -> Vec<Diagnostic> {
    let mut dir = env::temp_dir();
    dir.push("kelorin-lsp");
    if fs::create_dir_all(&dir).is_err() {
        return vec![Diagnostic::new(
            &display.to_string_lossy(),
            1,
            1,
            "cannot create temporary analysis directory",
        )];
    }
    let file = dir.join("document.kn");
    if fs::write(&file, text).is_err() {
        return vec![Diagnostic::new(
            &display.to_string_lossy(),
            1,
            1,
            "cannot write temporary analysis document",
        )];
    }
    match frontend::compile(&file) {
        Ok(_) => Vec::new(),
        Err(mut diagnostic) => {
            diagnostic.path = display.to_string_lossy().into_owned();
            vec![diagnostic]
        }
    }
}

pub fn serve() -> Result<(), Diagnostic> {
    let stdin = io::stdin();
    let mut stdin = stdin.lock();
    let mut stdout = io::stdout();
    let mut documents: HashMap<String, String> = HashMap::new();
    let mut shutdown = false;

    while let Some(message) = read_message(&mut stdin)
        .map_err(|e| Diagnostic::new("kelorin-lsp", 1, 1, format!("lsp read failed: {e}")))?
    {
        let method = field(&message, "method").unwrap_or("");
        let id = field(&message, "id");

        if method == "initialize" {
            let body = format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"capabilities\":{{\"textDocumentSync\":1}},\"serverInfo\":{{\"name\":\"kelorin-lsp\",\"version\":\"0.13.0\"}}}}}}",
                id.unwrap_or("null")
            );
            write_message(&mut stdout, &body).map_err(|e| {
                Diagnostic::new("kelorin-lsp", 1, 1, format!("lsp write failed: {e}"))
            })?;
            continue;
        }
        if method == "initialized" || method == "textDocument/didSave" {
            continue;
        }
        if method == "shutdown" {
            shutdown = true;
            let body = format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":null}}",
                id.unwrap_or("null")
            );
            write_message(&mut stdout, &body).map_err(|e| {
                Diagnostic::new("kelorin-lsp", 1, 1, format!("lsp write failed: {e}"))
            })?;
            continue;
        }
        if method == "exit" {
            break;
        }
        if method == "textDocument/didOpen" || method == "textDocument/didChange" {
            let uri = field(&message, "uri").unwrap_or("").to_string();
            let text = if method == "textDocument/didOpen" {
                field(&message, "text").unwrap_or("").to_string()
            } else {
                field(&message, "text")
                    .map(str::to_string)
                    .unwrap_or_else(|| documents.get(&uri).cloned().unwrap_or_default())
            };
            documents.insert(uri.clone(), text.clone());
            let diagnostics = diagnose(&uri_to_path(&uri), &text);
            publish_diagnostics(&mut stdout, &uri, &diagnostics).map_err(|e| {
                Diagnostic::new("kelorin-lsp", 1, 1, format!("lsp write failed: {e}"))
            })?;
            continue;
        }
        if method == "textDocument/didClose" {
            if let Some(uri) = field(&message, "uri") {
                documents.remove(uri);
                publish_diagnostics(&mut stdout, uri, &[]).map_err(|e| {
                    Diagnostic::new("kelorin-lsp", 1, 1, format!("lsp write failed: {e}"))
                })?;
            }
            continue;
        }
        if let Some(id) = id {
            let body = format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"error\":{{\"code\":-32601,\"message\":\"Method not found\"}}}}"
            );
            write_message(&mut stdout, &body).map_err(|e| {
                Diagnostic::new("kelorin-lsp", 1, 1, format!("lsp write failed: {e}"))
            })?;
        }
    }

    if shutdown {
        Ok(())
    } else {
        Err(Diagnostic::new(
            "kelorin-lsp",
            1,
            1,
            "language server exited before shutdown",
        ))
    }
}
