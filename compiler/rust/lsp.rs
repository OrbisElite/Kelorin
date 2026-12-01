//! ==========================================================================
//! KELORIN / Language server (minimal)
//!
//! File     : compiler/rust/lsp.rs
//! Purpose  : Speak a minimal LSP subset over stdio for local diagnostics.
//! Contract : Offline only; reuses compiler frontend diagnostics.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{frontend, identity, program::Diagnostic};
use std::{
    collections::HashMap,
    env, fs,
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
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

fn json_unescape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('"') => out.push('"'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('u') => {
                let mut hex = String::new();
                for _ in 0..4 {
                    if let Some(h) = chars.next() {
                        hex.push(h);
                    }
                }
                if let Ok(value) = u32::from_str_radix(&hex, 16) {
                    if let Some(c) = char::from_u32(value) {
                        out.push(c);
                    }
                }
            }
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

fn field_raw<'a>(body: &'a str, key: &str) -> Option<&'a str> {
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

fn field(body: &str, key: &str) -> Option<String> {
    field_raw(body, key).map(json_unescape)
}

fn field_u32(body: &str, key: &str) -> Option<u32> {
    field_raw(body, key)?.parse().ok()
}

fn last_string_field(body: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{key}\"");
    let mut last = None;
    let mut search = body;
    let mut offset = 0usize;
    while let Some(rel) = search.find(&pattern) {
        let abs = offset + rel;
        let after = &body[abs + pattern.len()..];
        let after = after.trim_start_matches(|c: char| c.is_whitespace() || c == ':');
        if let Some(rest) = after.strip_prefix('"') {
            let mut escaped = false;
            let mut end = None;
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
                    end = Some(i);
                    break;
                }
            }
            if let Some(i) = end {
                last = Some(json_unescape(&rest[..i]));
            }
        }
        offset = abs + pattern.len();
        search = &body[offset..];
    }
    last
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
        let end_line = diagnostic.end_line.saturating_sub(1);
        let end_character = diagnostic.end_column.saturating_sub(1);
        let code = diagnostic
            .code
            .as_deref()
            .map(|c| format!(",\"code\":{}", json_string(c)))
            .unwrap_or_default();
        items.push_str(&format!(
            "{{\"range\":{{\"start\":{{\"line\":{line},\"character\":{character}}},\"end\":{{\"line\":{end_line},\"character\":{end_character}}}}},\"severity\":1,\"source\":\"kelorin\"{code},\"message\":{}}}",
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
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    dir.push(format!("kelorin-lsp-{stamp}-{}", std::process::id()));
    if fs::create_dir_all(&dir).is_err() {
        return vec![Diagnostic::new(
            &display.to_string_lossy(),
            1,
            1,
            "cannot create temporary analysis directory",
        )];
    }
    let file = dir.join("document.kn");
    let write_result = fs::write(&file, text);
    let diagnostics = if write_result.is_err() {
        vec![Diagnostic::new(
            &display.to_string_lossy(),
            1,
            1,
            "cannot write temporary analysis document",
        )]
    } else {
        match frontend::compile(&file) {
            Ok(_) => Vec::new(),
            Err(mut diagnostic) => {
                diagnostic.path = display.to_string_lossy().into_owned();
                vec![diagnostic]
            }
        }
    };
    let _ = fs::remove_dir_all(&dir);
    diagnostics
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
        let method = field(&message, "method").unwrap_or_default();
        let id = field_raw(&message, "id");

        if method == "initialize" {
            let body = format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{{\"capabilities\":{{\"textDocumentSync\":1,\"definitionProvider\":true,\"referencesProvider\":true,\"documentFormattingProvider\":true}},\"serverInfo\":{{\"name\":\"kelorin-lsp\",\"version\":\"{}\"}}}}}}",
                id.unwrap_or("null"),
                identity::COMPILER_VERSION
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
            let uri = field(&message, "uri").unwrap_or_default();
            // didChange sends text inside contentChanges[]; take the last "text" string.
            let text = last_string_field(&message, "text")
                .unwrap_or_else(|| documents.get(&uri).cloned().unwrap_or_default());
            documents.insert(uri.clone(), text.clone());
            let diagnostics = diagnose(&uri_to_path(&uri), &text);
            publish_diagnostics(&mut stdout, &uri, &diagnostics).map_err(|e| {
                Diagnostic::new("kelorin-lsp", 1, 1, format!("lsp write failed: {e}"))
            })?;
            continue;
        }
        if method == "textDocument/didClose" {
            if let Some(uri) = field(&message, "uri") {
                documents.remove(&uri);
                publish_diagnostics(&mut stdout, &uri, &[]).map_err(|e| {
                    Diagnostic::new("kelorin-lsp", 1, 1, format!("lsp write failed: {e}"))
                })?;
            }
            continue;
        }
        if method == "textDocument/definition" {
            if let Some(request_id) = &id {
                let uri = field(&message, "uri").unwrap_or_default();
                let line = field_u32(&message, "line").unwrap_or(0);
                let character = field_u32(&message, "character").unwrap_or(0);
                let text = documents.get(&uri).cloned().unwrap_or_default();
                let body = match crate::navigate::definition(&text, line, character) {
                    Some(loc) => format!(
                        "{{\"jsonrpc\":\"2.0\",\"id\":{request_id},\"result\":{{\"uri\":{},\"range\":{{\"start\":{{\"line\":{},\"character\":{}}},\"end\":{{\"line\":{},\"character\":{}}}}}}}}}",
                        json_string(&uri),
                        loc.line,
                        loc.column,
                        loc.line,
                        loc.end_column
                    ),
                    None => format!(
                        "{{\"jsonrpc\":\"2.0\",\"id\":{request_id},\"result\":null}}"
                    ),
                };
                write_message(&mut stdout, &body).map_err(|e| {
                    Diagnostic::new("kelorin-lsp", 1, 1, format!("lsp write failed: {e}"))
                })?;
            }
            continue;
        }
        if method == "textDocument/references" {
            if let Some(request_id) = &id {
                let uri = field(&message, "uri").unwrap_or_default();
                let line = field_u32(&message, "line").unwrap_or(0);
                let character = field_u32(&message, "character").unwrap_or(0);
                let include_declaration = !message.contains("\"includeDeclaration\":false");
                let text = documents.get(&uri).cloned().unwrap_or_default();
                let locs = crate::navigate::references(&text, line, character, include_declaration);
                let items = locs
                    .iter()
                    .map(|loc| {
                        format!(
                            "{{\"uri\":{},\"range\":{{\"start\":{{\"line\":{},\"character\":{}}},\"end\":{{\"line\":{},\"character\":{}}}}}}}",
                            json_string(&uri),
                            loc.line,
                            loc.column,
                            loc.line,
                            loc.end_column
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                let body = format!(
                    "{{\"jsonrpc\":\"2.0\",\"id\":{request_id},\"result\":[{items}]}}"
                );
                write_message(&mut stdout, &body).map_err(|e| {
                    Diagnostic::new("kelorin-lsp", 1, 1, format!("lsp write failed: {e}"))
                })?;
            }
            continue;
        }
        if method == "textDocument/formatting" {
            if let Some(request_id) = &id {
                let uri = field(&message, "uri").unwrap_or_default();
                let text = documents.get(&uri).cloned().unwrap_or_default();
                let formatted = crate::format::format_text(&text);
                let body = if formatted == text {
                    format!("{{\"jsonrpc\":\"2.0\",\"id\":{request_id},\"result\":[]}}")
                } else {
                    let end_line = text.split('\n').count().saturating_sub(1);
                    let end_char = text.split('\n').last().map(|l| l.chars().count()).unwrap_or(0);
                    format!(
                        "{{\"jsonrpc\":\"2.0\",\"id\":{request_id},\"result\":[{{\"range\":{{\"start\":{{\"line\":0,\"character\":0}},\"end\":{{\"line\":{end_line},\"character\":{end_char}}}}},\"newText\":{}}}]}}",
                        json_string(&formatted)
                    )
                };
                write_message(&mut stdout, &body).map_err(|e| {
                    Diagnostic::new("kelorin-lsp", 1, 1, format!("lsp write failed: {e}"))
                })?;
                documents.insert(uri, formatted);
            }
            continue;
        }
        if let Some(request_id) = id {
            if !shutdown {
                let body = format!(
                    "{{\"jsonrpc\":\"2.0\",\"id\":{request_id},\"error\":{{\"code\":-32601,\"message\":\"method not found\"}}}}"
                );
                write_message(&mut stdout, &body).map_err(|e| {
                    Diagnostic::new("kelorin-lsp", 1, 1, format!("lsp write failed: {e}"))
                })?;
            }
        }
    }
    Ok(())
}
