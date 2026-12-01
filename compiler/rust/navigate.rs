//! ==========================================================================
//! KELORIN / Lightweight source navigation
//!
//! File     : compiler/rust/navigate.rs
//! Purpose  : Local definition / reference index for LSP without full semantics.
//! Contract : Identifier-based; same-file only; UTF-8 scalar columns.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

#[derive(Clone, Debug)]
pub struct Location {
    pub line: u32,   // 0-based
    pub column: u32, // 0-based
    pub end_column: u32,
}

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_ascii_alphabetic()
}
fn is_ident_continue(c: char) -> bool {
    c == '_' || c.is_ascii_alphanumeric()
}

fn identifiers(text: &str) -> Vec<(String, Location)> {
    let mut out = Vec::new();
    for (line_idx, line) in text.split('\n').enumerate() {
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0usize;
        while i < chars.len() {
            if !is_ident_start(chars[i]) {
                i += 1;
                continue;
            }
            let start = i;
            i += 1;
            while i < chars.len() && is_ident_continue(chars[i]) {
                i += 1;
            }
            let name: String = chars[start..i].iter().collect();
            // Skip keywords that are never binding targets for navigation.
            if matches!(
                name.as_str(),
                "fn" | "let" | "var" | "if" | "else" | "while" | "return" | "true" | "false"
                    | "import" | "as" | "export"
            ) {
                continue;
            }
            out.push((
                name,
                Location {
                    line: line_idx as u32,
                    column: start as u32,
                    end_column: i as u32,
                },
            ));
        }
    }
    out
}

fn declarations(text: &str) -> Vec<(String, Location)> {
    let mut decls = Vec::new();
    for (line_idx, line) in text.split('\n').enumerate() {
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        for prefix in ["export fn ", "fn ", "let ", "var "] {
            if let Some(rest) = trimmed.strip_prefix(prefix) {
                let name: String = rest
                    .chars()
                    .take_while(|c| is_ident_continue(*c))
                    .collect();
                if name.is_empty() {
                    continue;
                }
                let col = indent + prefix.len();
                decls.push((
                    name.clone(),
                    Location {
                        line: line_idx as u32,
                        column: col as u32,
                        end_column: (col + name.len()) as u32,
                    },
                ));
            }
        }
    }
    decls
}

fn name_at(text: &str, line: u32, character: u32) -> Option<String> {
    let line_text = text.split('\n').nth(line as usize)?;
    let chars: Vec<char> = line_text.chars().collect();
    if chars.is_empty() {
        return None;
    }
    let mut idx = character as usize;
    if idx >= chars.len() {
        idx = chars.len().saturating_sub(1);
    }
    if !is_ident_continue(chars[idx]) {
        if idx > 0 && is_ident_continue(chars[idx - 1]) {
            idx -= 1;
        } else {
            return None;
        }
    }
    let mut start = idx;
    while start > 0 && is_ident_continue(chars[start - 1]) {
        start -= 1;
    }
    if !is_ident_start(chars[start]) {
        return None;
    }
    let mut end = idx + 1;
    while end < chars.len() && is_ident_continue(chars[end]) {
        end += 1;
    }
    Some(chars[start..end].iter().collect())
}

pub fn definition(text: &str, line: u32, character: u32) -> Option<Location> {
    let name = name_at(text, line, character)?;
    declarations(text)
        .into_iter()
        .find(|(n, _)| *n == name)
        .map(|(_, loc)| loc)
}

pub fn references(text: &str, line: u32, character: u32, include_declaration: bool) -> Vec<Location> {
    let Some(name) = name_at(text, line, character) else {
        return Vec::new();
    };
    let decls: Vec<Location> = declarations(text)
        .into_iter()
        .filter(|(n, _)| *n == name)
        .map(|(_, loc)| loc)
        .collect();
    let mut locs: Vec<Location> = identifiers(text)
        .into_iter()
        .filter(|(n, _)| *n == name)
        .map(|(_, loc)| loc)
        .collect();
    if !include_declaration {
        locs.retain(|loc| {
            !decls
                .iter()
                .any(|d| d.line == loc.line && d.column == loc.column)
        });
    }
    locs
}
