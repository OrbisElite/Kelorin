//! ==========================================================================
//! KELORIN / Source formatter
//!
//! File     : compiler/rust/format.rs
//! Purpose  : Enforce LF hygiene plus brace-aware four-space indentation.
//! Contract : Layout only; does not change tokens or semantics.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::program::{Diagnostic, Outcome, SOURCE_LIMIT};
use std::{fs, path::Path};

/// Normalize source text: LF endings, strip trailing spaces, brace-aware indent,
/// ensure a final newline.
pub fn format_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut depth: i32 = 0;
    let mut index = 0usize;
    let lines: Vec<&str> = text.split('\n').collect();
    for line in lines {
        let trimmed_end = line.trim_end_matches([' ', '\t', '\r']);
        let content = trimmed_end.trim_start_matches([' ', '\t']);
        if index > 0 {
            out.push('\n');
        }
        if !content.is_empty() {
            let mut line_depth = depth;
            let leading_closes = content.chars().take_while(|c| *c == '}').count() as i32;
            line_depth -= leading_closes;
            if line_depth < 0 {
                line_depth = 0;
            }
            for _ in 0..(line_depth * 4) {
                out.push(' ');
            }
            out.push_str(content);
            for ch in content.chars() {
                match ch {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
            }
            if depth < 0 {
                depth = 0;
            }
        }
        index += 1;
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// Format a `.kn` file in place. Returns true when the file changed.
pub fn format_file(path: &Path, check_only: bool) -> Outcome<bool> {
    let at = path.to_string_lossy();
    let original = fs::read(path).map_err(|e| {
        Diagnostic::new(&at, 1, 1, format!("cannot open source: {e}"))
    })?;
    if original.len() > SOURCE_LIMIT {
        return Err(Diagnostic::new(&at, 1, 1, "source exceeds format limit"));
    }
    if original.iter().any(|b| *b == 0) {
        return Err(Diagnostic::new(&at, 1, 1, "source contains a NUL byte"));
    }
    let text = std::str::from_utf8(&original).map_err(|_| {
        Diagnostic::new(&at, 1, 1, "source must be UTF-8")
    })?;
    let formatted = format_text(text);
    if formatted.as_bytes() == original.as_slice() {
        return Ok(false);
    }
    if check_only {
        return Err(Diagnostic::new(
            &at,
            1,
            1,
            "source needs formatting (run: kelorin format <file.kn>)",
        ));
    }
    fs::write(path, formatted.as_bytes()).map_err(|e| {
        Diagnostic::new(&at, 1, 1, format!("cannot write formatted source: {e}"))
    })?;
    Ok(true)
}
