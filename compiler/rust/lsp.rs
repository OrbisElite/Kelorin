//! ==========================================================================
//! KELORIN / Language server
//!
//! File     : compiler/rust/lsp.rs
//! Purpose  : Run the session: document state, diagnostics, and formatting.
//! Contract : Offline only; reports what the check command reports. Framing is
//!            in lsp_wire, editor positions in lsp_text, and every other
//!            language feature in lsp_features.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{
    check, identity,
    json::{quote as json_string, Json},
    lsp_features,
    lsp_text::{use_editor_columns, LineIndex},
    lsp_wire::{self, respond, respond_error, write_message, Incoming},
    navigate::{self, Documents},
    program::Diagnostic,
};
use std::{
    io::{self, Write},
    path::PathBuf,
};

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
        let severity = if diagnostic.is_error() { 1 } else { 2 };
        let code = diagnostic
            .code
            .as_deref()
            .map(|c| format!(",\"code\":{}", json_string(c)))
            .unwrap_or_default();
        items.push_str(&format!(
            "{{\"range\":{{\"start\":{{\"line\":{line},\"character\":{character}}},\"end\":{{\"line\":{end_line},\"character\":{end_character}}}}},\"severity\":{severity},\"source\":\"kelorin\"{code},\"message\":{}}}",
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

/// Check one document as it is in the editor, together with the unsaved text
/// of every other open document.
fn diagnose(uri: &str, documents: &Documents) -> Vec<Diagnostic> {
    let locate = |uri: &str| navigate::canonical(uri).unwrap_or_else(|| PathBuf::from(uri));
    let open = documents
        .iter()
        .map(|(uri, text)| (locate(uri), text.clone()))
        .collect();
    check::check_document(&locate(uri), open).unwrap_or_else(|error| vec![error])
}

/// Publish the diagnostics of an open document.
fn refresh(stdout: &mut impl Write, uri: &str, documents: &Documents) -> io::Result<()> {
    let Some(text) = documents.get(uri) else {
        return Ok(());
    };
    let mut diagnostics = diagnose(uri, documents);
    use_editor_columns(text, &mut diagnostics);
    publish_diagnostics(stdout, uri, &diagnostics)
}

fn format_edits(text: &str) -> Json {
    let formatted = crate::format::format_text(text);
    if formatted == text {
        return Json::List(Vec::new());
    }
    Json::List(vec![Json::object([
        ("range", LineIndex::new(text).range(0, text.len())),
        ("newText", Json::Text(formatted)),
    ])])
}

fn capabilities() -> String {
    format!(
        "{{\"capabilities\":{{\"textDocumentSync\":{{\"openClose\":true,\"change\":1,\"save\":true}},\"documentFormattingProvider\":true,{}}},\"serverInfo\":{{\"name\":\"kelorin-lsp\",\"version\":\"{}\"}}}}",
        lsp_features::CAPABILITIES,
        identity::COMPILER_VERSION
    )
}

#[derive(PartialEq)]
enum Phase {
    Starting,
    Running,
    Stopping,
}

struct Session<W: Write> {
    out: W,
    documents: Documents,
    phase: Phase,
}

impl<W: Write> Session<W> {
    fn request(&mut self, id: &Json, method: &str, params: &Json) -> io::Result<()> {
        let out = &mut self.out;
        match (&self.phase, method) {
            (Phase::Starting, "initialize") => {
                self.phase = Phase::Running;
                write_message(
                    out,
                    &format!(
                        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}",
                        id.encode(),
                        capabilities()
                    ),
                )
            }
            (Phase::Starting, _) => respond_error(
                out,
                id,
                lsp_wire::NOT_INITIALIZED,
                "server is not initialized",
            ),
            (Phase::Stopping, _) | (_, "initialize") => respond_error(
                out,
                id,
                lsp_wire::INVALID_REQUEST,
                "request is not valid in this state",
            ),
            (_, "shutdown") => {
                self.phase = Phase::Stopping;
                respond(out, id, Json::Null)
            }
            (_, "textDocument/formatting") => {
                let uri = params.text_at(&["textDocument", "uri"]).unwrap_or("");
                let edits = self.documents.get(uri).map(|text| format_edits(text));
                respond(out, id, edits.unwrap_or(Json::Null))
            }
            _ => match lsp_features::handle(method, params, &self.documents) {
                Some(result) => respond(out, id, result),
                None => respond_error(out, id, lsp_wire::METHOD_NOT_FOUND, "method not found"),
            },
        }
    }

    fn notification(&mut self, method: &str, params: &Json) -> io::Result<()> {
        let uri = params.text_at(&["textDocument", "uri"]);
        let (Phase::Running, Some(uri)) = (&self.phase, uri) else {
            return Ok(());
        };
        match method {
            "textDocument/didOpen" => self.replace(uri, params.text_at(&["textDocument", "text"])),
            "textDocument/didChange" => {
                // Changes carry the whole document, so only the last one counts.
                let last = match params.at(&["contentChanges"]) {
                    Some(Json::List(changes)) => changes.last(),
                    _ => None,
                };
                self.replace(uri, last.and_then(|change| change.text_at(&["text"])))
            }
            // A saved module can fix or break the files that import it.
            "textDocument/didSave" => self
                .documents
                .keys()
                .try_for_each(|uri| refresh(&mut self.out, uri, &self.documents)),
            "textDocument/didClose" => {
                self.documents.remove(uri);
                publish_diagnostics(&mut self.out, uri, &[])
            }
            _ => Ok(()),
        }
    }

    fn replace(&mut self, uri: &str, text: Option<&str>) -> io::Result<()> {
        if let Some(text) = text {
            self.documents.insert(uri.to_owned(), text.to_owned());
        }
        refresh(&mut self.out, uri, &self.documents)
    }

    /// Handle one message. Returns false when the client asks to exit.
    fn dispatch(&mut self, message: Incoming) -> io::Result<bool> {
        let message = match message {
            Incoming::Message(message) => message,
            Incoming::Rejected(code, reason) => {
                respond_error(&mut self.out, &Json::Null, code, reason)?;
                return Ok(true);
            }
            Incoming::End => return Ok(false),
        };
        // Without a method this is a reply, and the server sends no requests.
        let Some(method) = message.text_at(&["method"]) else {
            return Ok(true);
        };
        let params = message.at(&["params"]).unwrap_or(&Json::Null);
        match message.at(&["id"]) {
            Some(id) => self.request(id, method, params)?,
            None if method == "exit" => return Ok(false),
            None => self.notification(method, params)?,
        }
        Ok(true)
    }
}

pub fn serve() -> Result<(), Diagnostic> {
    let failure = |e: io::Error| Diagnostic::new("kelorin-lsp", 1, 1, format!("lsp failed: {e}"));
    let mut stdin = io::stdin().lock();
    let mut session = Session {
        out: io::stdout(),
        documents: Documents::new(),
        phase: Phase::Starting,
    };
    loop {
        let message = lsp_wire::read_message(&mut stdin).map_err(failure)?;
        let ended = matches!(message, Incoming::End);
        if !session.dispatch(message).map_err(failure)? {
            // The protocol asks for a failure status when `exit` arrives
            // without `shutdown`. A closed pipe only means the client is gone.
            if !ended && session.phase != Phase::Stopping {
                return Err(Diagnostic::new("kelorin-lsp", 1, 1, "exit before shutdown"));
            }
            return Ok(());
        }
    }
}
