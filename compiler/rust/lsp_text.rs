//! ==========================================================================
//! KELORIN / Editor positions
//!
//! File     : compiler/rust/lsp_text.rs
//! Purpose  : Convert between byte offsets and editor line/column pairs.
//! Contract : Editors count UTF-16 units from zero; the compiler counts UTF-8
//!            bytes from one. Out-of-range positions clamp to the text.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{json::Json, program::Diagnostic};

pub struct LineIndex<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> LineIndex<'a> {
    pub fn new(text: &'a str) -> Self {
        let breaks = text.bytes().enumerate().filter(|(_, b)| *b == b'\n');
        let starts = std::iter::once(0).chain(breaks.map(|(i, _)| i + 1));
        Self {
            text,
            starts: starts.collect(),
        }
    }

    /// Text of one line without its terminator.
    fn line(&self, line: usize) -> &'a str {
        let start = self.starts[line];
        let end = self.starts.get(line + 1).map_or(self.text.len(), |n| n - 1);
        let content = &self.text[start..end];
        content.strip_suffix('\r').unwrap_or(content)
    }

    pub fn offset(&self, line: usize, character: usize) -> usize {
        if line >= self.starts.len() {
            return self.text.len();
        }
        let content = self.line(line);
        let mut units = 0;
        for (at, ch) in content.char_indices() {
            if units >= character {
                return self.starts[line] + at;
            }
            units += ch.len_utf16();
        }
        self.starts[line] + content.len()
    }

    pub fn position(&self, offset: usize) -> (usize, usize) {
        let line = self.starts.partition_point(|start| *start <= offset) - 1;
        (line, self.units(line, offset - self.starts[line]))
    }

    pub fn range(&self, start: usize, end: usize) -> Json {
        Json::object([
            ("start", self.place(start)),
            ("end", self.place(end.max(start))),
        ])
    }

    fn place(&self, offset: usize) -> Json {
        let (line, character) = self.position(offset);
        Json::object([
            ("line", Json::number(line)),
            ("character", Json::number(character)),
        ])
    }

    /// UTF-16 length of the first `bytes` bytes of a line.
    fn units(&self, line: usize, bytes: usize) -> usize {
        self.text[self.starts[line]..]
            .char_indices()
            .take_while(|(at, _)| *at < bytes)
            .map(|(_, ch)| ch.len_utf16())
            .sum()
    }

    fn editor_column(&self, line: u32, column: u32) -> u32 {
        let line = line.saturating_sub(1) as usize;
        if line >= self.starts.len() {
            return column;
        }
        let bytes = column.saturating_sub(1) as usize;
        // A span may end past the line, for example after a line break.
        self.units(line, bytes.min(self.line(line).len())) as u32 + 1
    }
}

/// Restate compiler columns, which count bytes, in the unit editors expect.
pub fn use_editor_columns(text: &str, diagnostics: &mut [Diagnostic]) {
    let lines = LineIndex::new(text);
    for item in diagnostics {
        item.column = lines.editor_column(item.line, item.column);
        item.end_column = lines.editor_column(item.end_line, item.end_column);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_count_utf16_units() {
        let text = "é😀x\r\ny";
        let lines = LineIndex::new(text);
        assert_eq!(lines.position(6), (0, 3));
        assert_eq!(lines.offset(0, 3), 6);
        assert_eq!(lines.offset(0, 2), 6, "inside a pair rounds up");
        assert_eq!(lines.offset(0, 99), 7, "stays before the line break");
        assert_eq!(lines.position(9), (1, 0));
        assert_eq!(lines.offset(9, 0), text.len());
    }

    #[test]
    fn diagnostics_move_to_editor_columns() {
        let mut items = [Diagnostic::new("a.kn", 1, 7, "x"), {
            Diagnostic::new("a.kn", 9, 9, "past the end")
        }];
        use_editor_columns("é😀x", &mut items);
        assert_eq!((items[0].column, items[0].end_column), (4, 4));
        assert_eq!(items[1].column, 9);
    }
}
