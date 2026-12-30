//! ==========================================================================
//! KELORIN / Source outline
//!
//! File     : compiler/rust/outline.rs
//! Purpose  : Describe the names and scopes of a document while it is edited.
//! Contract : Accepts incomplete source and never fails. The frontend remains
//!            the authority on whether a program is valid.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use std::collections::HashMap;

pub const KEYWORDS: [&str; 15] = [
    "fn", "let", "var", "if", "else", "while", "for", "break", "continue", "return", "true",
    "false", "import", "as", "export",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TokenKind {
    Name,
    Keyword,
    Number,
    Text,
    Comment,
    Symbol(u8),
}

#[derive(Clone, Copy, Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
}

impl Token {
    pub fn text<'a>(&self, source: &'a str) -> &'a str {
        &source[self.start..self.end]
    }
}

/// Split source into tokens. An unfinished string ends with its line.
pub fn tokenize(source: &str) -> Vec<Token> {
    let bytes = source.as_bytes();
    let run = |from: usize, accept: fn(&u8) -> bool| {
        from + bytes[from..].iter().take_while(|b| accept(b)).count()
    };
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let start = at;
        let kind = match bytes[at] {
            byte if byte.is_ascii_whitespace() => {
                at += 1;
                continue;
            }
            b'/' if bytes.get(at + 1) == Some(&b'/') => {
                at = run(at, |b| *b != b'\n');
                TokenKind::Comment
            }
            b'"' => {
                at = string_end(bytes, at);
                TokenKind::Text
            }
            byte if byte.is_ascii_digit() => {
                at = number_end(bytes, at);
                TokenKind::Number
            }
            byte if byte == b'_' || byte.is_ascii_alphabetic() => {
                at = run(at, |b| *b == b'_' || b.is_ascii_alphanumeric());
                if KEYWORDS.contains(&&source[start..at]) {
                    TokenKind::Keyword
                } else {
                    TokenKind::Name
                }
            }
            byte => {
                at = run(at + 1, |b| (0x80..0xc0).contains(b));
                TokenKind::Symbol(byte)
            }
        };
        tokens.push(Token {
            kind,
            start,
            end: at,
        });
    }
    tokens
}

fn string_end(bytes: &[u8], start: usize) -> usize {
    let mut at = start + 1;
    while at < bytes.len() && bytes[at] != b'\n' {
        match bytes[at] {
            b'"' => return at + 1,
            b'\\' if bytes.get(at + 1).is_some_and(|b| *b != b'\n') => at += 2,
            _ => at += 1,
        }
    }
    at.min(bytes.len())
}

fn number_end(bytes: &[u8], start: usize) -> usize {
    let digit = |at: usize| bytes.get(at).is_some_and(u8::is_ascii_digit);
    let skip = |mut at: usize| {
        while digit(at) {
            at += 1;
        }
        at
    };
    let mut at = skip(start);
    if bytes.get(at) == Some(&b'.') && digit(at + 1) {
        at = skip(at + 1);
    }
    if matches!(bytes.get(at), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(at + 1), Some(b'+' | b'-')));
        if digit(at + 1 + sign) {
            at = skip(at + 1 + sign);
        }
    }
    at
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    Function,
    Constant,
    Variable,
    Parameter,
    Module,
}

#[derive(Clone, Debug)]
pub struct Declaration {
    pub name: String,
    pub role: Role,
    /// Range of the name itself.
    pub start: usize,
    pub end: usize,
    /// Range of the whole declaration.
    pub from: usize,
    pub to: usize,
    pub scope: usize,
    pub exported: bool,
    pub parameters: Vec<String>,
    /// Import path of a module alias, without quotes.
    pub path: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    File,
    /// From the parameter list to the closing brace of the body.
    Function,
    Block,
    MapLiteral,
    /// Clauses of a `for`, with the number of open parentheses.
    LoopHeader(usize),
    LoopBody,
}

#[derive(Clone, Debug)]
struct Scope {
    start: usize,
    end: usize,
    parent: usize,
    shape: Shape,
}

/// A name that reads or writes a binding.
#[derive(Clone, Copy, Debug)]
struct Use {
    token: usize,
    scope: usize,
}

pub struct Outline<'a> {
    pub source: &'a str,
    /// Every token except comments.
    pub tokens: Vec<Token>,
    pub comments: Vec<Token>,
    pub declarations: Vec<Declaration>,
    scopes: Vec<Scope>,
    uses: Vec<Use>,
    by_name: HashMap<String, Vec<usize>>,
}

impl<'a> Outline<'a> {
    pub fn new(source: &'a str) -> Self {
        let (comments, tokens) = tokenize(source)
            .into_iter()
            .partition(|token| token.kind == TokenKind::Comment);
        let mut builder = Builder {
            outline: Outline {
                source,
                tokens,
                comments,
                declarations: Vec::new(),
                scopes: vec![Scope {
                    start: 0,
                    end: source.len() + 1,
                    parent: 0,
                    shape: Shape::File,
                }],
                uses: Vec::new(),
                by_name: HashMap::new(),
            },
            open: vec![0],
            awaiting_body: None,
        };
        builder.run();
        builder.outline
    }

    /// Text of a token, or nothing when the index is outside the document.
    pub fn word(&self, index: usize) -> &'a str {
        self.tokens
            .get(index)
            .map_or("", |token| token.text(self.source))
    }

    pub fn is_symbol(&self, index: usize, symbol: u8) -> bool {
        self.tokens.get(index).map(|token| token.kind) == Some(TokenKind::Symbol(symbol))
    }

    pub fn is_name(&self, index: usize) -> bool {
        self.tokens.get(index).map(|token| token.kind) == Some(TokenKind::Name)
    }

    /// The name touching an offset, including directly after its last letter.
    pub fn name_at(&self, offset: usize) -> Option<usize> {
        let index = self.tokens.partition_point(|token| token.end < offset);
        (index..index + 2)
            .find(|i| self.is_name(*i) && self.tokens[*i].start <= offset)
            .filter(|i| self.tokens[*i].end >= offset)
    }

    /// Whether an offset is inside a comment or a string.
    pub fn is_prose(&self, offset: usize) -> bool {
        let covering = |tokens: &[Token]| {
            let index = tokens.partition_point(|token| token.end < offset);
            tokens.get(index).copied().filter(|t| t.start < offset)
        };
        covering(&self.comments).is_some()
            || covering(&self.tokens).is_some_and(|token| {
                let text = token.text(self.source);
                let closed = text.len() > 1 && text.ends_with('"');
                token.kind == TokenKind::Text && (offset < token.end || !closed)
            })
    }

    /// The binding a name refers to at an offset.
    pub fn resolve(&self, name: &str, offset: usize) -> Option<&Declaration> {
        self.resolve_from(self.scope_at(offset), name, offset)
    }

    fn resolve_from(&self, scope: usize, name: &str, offset: usize) -> Option<&Declaration> {
        let candidates = self.by_name.get(name)?;
        let mut scope = scope;
        let mut deferred = false;
        loop {
            let mut here = candidates
                .iter()
                .map(|index| &self.declarations[*index])
                .filter(|item| item.scope == scope);
            // A function body runs later, so it may use names that its
            // enclosing scopes declare further down.
            let found = here
                .clone()
                .filter(|item| item.start <= offset)
                .last()
                .or_else(|| here.next().filter(|_| deferred));
            if found.is_some() || scope == 0 {
                return found;
            }
            deferred |= self.scopes[scope].shape == Shape::Function;
            scope = self.scopes[scope].parent;
        }
    }

    fn scope_at(&self, offset: usize) -> usize {
        self.scopes
            .iter()
            .rposition(|scope| scope.start <= offset && offset < scope.end)
            .unwrap_or(0)
    }

    /// Every binding visible at an offset in source order, without shadowed ones.
    pub fn visible(&self, offset: usize) -> Vec<&Declaration> {
        let scope = self.scope_at(offset);
        let names = self.by_name.keys();
        let mut found: Vec<&Declaration> = names
            .filter_map(|name| self.resolve_from(scope, name, offset))
            .collect();
        found.sort_by_key(|item| item.start);
        found
    }

    /// Tokens that refer to the same binding as `declaration`.
    pub fn uses_of(&self, declaration: &Declaration) -> Vec<Token> {
        self.uses_where(&declaration.name, |found| {
            found.is_some_and(|item| item.start == declaration.start)
        })
    }

    /// Tokens with a name that no declaration in the document explains.
    pub fn unbound_uses(&self, name: &str) -> Vec<Token> {
        self.uses_where(name, |found| found.is_none())
    }

    fn uses_where(&self, name: &str, accept: impl Fn(Option<&Declaration>) -> bool) -> Vec<Token> {
        self.uses
            .iter()
            .filter(|item| self.word(item.token) == name)
            .filter(|item| {
                accept(self.resolve_from(item.scope, name, self.tokens[item.token].start))
            })
            .map(|item| self.tokens[item.token])
            .collect()
    }

    /// Comment lines written directly above a declaration.
    pub fn notes(&self, declaration: &Declaration) -> String {
        let mut lines = Vec::new();
        let mut below = declaration.from;
        let end = self.comments.partition_point(|c| c.end <= below);
        for comment in self.comments[..end].iter().rev() {
            let gap = &self.source[comment.end..below];
            let before = &self.source[..comment.start];
            let owns_line = before.trim_end_matches([' ', '\t']);
            let owns_line = owns_line.is_empty() || owns_line.ends_with('\n');
            if !owns_line || !gap.trim().is_empty() || gap.matches('\n').count() != 1 {
                break;
            }
            let text = comment.text(self.source).trim_start_matches('/').trim();
            // File banners describe the file, not its first declaration.
            if text.starts_with("====") {
                return String::new();
            }
            lines.push(text);
            below = comment.start;
        }
        lines.reverse();
        lines.join("\n")
    }
}

struct Builder<'a> {
    outline: Outline<'a>,
    open: Vec<usize>,
    /// Scope of a function whose opening brace has not been reached.
    awaiting_body: Option<usize>,
}

impl Builder<'_> {
    fn run(&mut self) {
        let mut at = 0;
        while at < self.outline.tokens.len() {
            at = match self.outline.tokens[at].kind {
                TokenKind::Keyword => self.keyword(at),
                TokenKind::Symbol(symbol) => self.symbol(at, symbol),
                TokenKind::Name => self.name(at),
                _ => at + 1,
            };
        }
        // Scopes still open while typing extend to the end of the document.
        for index in 0..self.outline.declarations.len() {
            let name = self.outline.declarations[index].name.clone();
            self.outline.by_name.entry(name).or_default().push(index);
        }
    }

    fn keyword(&mut self, at: usize) -> usize {
        match self.outline.word(at) {
            "fn" => self.function(at),
            "let" => self.binding(at, Role::Constant),
            "var" => self.binding(at, Role::Variable),
            "import" => self.import(at),
            "for" => {
                if self.outline.is_symbol(at + 1, b'(') {
                    self.enter(at + 1, Shape::LoopHeader(0));
                }
                at + 1
            }
            _ => at + 1,
        }
    }

    fn name(&mut self, at: usize) -> usize {
        // `alias.member` names something in another file.
        if at == 0 || !self.outline.is_symbol(at - 1, b'.') {
            let scope = self.scope();
            self.outline.uses.push(Use { token: at, scope });
        }
        at + 1
    }

    fn function(&mut self, at: usize) -> usize {
        if !self.outline.is_name(at + 1) {
            return at + 1;
        }
        let index = self.declare(at, at + 1, Role::Function);
        if !self.outline.is_symbol(at + 2, b'(') {
            return at + 2;
        }
        let scope = self.enter(at + 2, Shape::Function);
        self.awaiting_body = Some(scope);
        let mut next = at + 3;
        while self.outline.is_name(next) || self.outline.is_symbol(next, b',') {
            if self.outline.is_name(next) {
                self.declare(next, next, Role::Parameter);
                let name = self.outline.word(next).to_owned();
                self.outline.declarations[index].parameters.push(name);
            }
            next += 1;
        }
        next + usize::from(self.outline.is_symbol(next, b')'))
    }

    fn binding(&mut self, at: usize, role: Role) -> usize {
        if !self.outline.is_name(at + 1) {
            return at + 1;
        }
        let index = self.declare(at, at + 1, role);
        self.outline.declarations[index].to = self.statement_end(at + 1);
        at + 2
    }

    fn import(&mut self, at: usize) -> usize {
        let named = self.outline.word(at + 2) == "as" && self.outline.is_name(at + 3);
        let path = self.outline.word(at + 1);
        if !named || !path.starts_with('"') {
            return at + 1;
        }
        let path = path.trim_matches('"').to_owned();
        let index = self.declare(at, at + 3, Role::Module);
        self.outline.declarations[index].to = self.statement_end(at + 3);
        self.outline.declarations[index].path = path;
        at + 4
    }

    /// End of a simple statement, or of its line when `;` is still missing.
    fn statement_end(&self, at: usize) -> usize {
        let start = self.outline.tokens[at].end;
        let mut end = start;
        for token in &self.outline.tokens[at + 1..] {
            match token.kind {
                TokenKind::Symbol(b';') => return token.end,
                TokenKind::Keyword
                    if !matches!(token.text(self.outline.source), "true" | "false") =>
                {
                    return end;
                }
                _ => end = token.end,
            }
        }
        end
    }

    fn declare(&mut self, first: usize, name: usize, role: Role) -> usize {
        let exported = first > 0 && self.outline.word(first - 1) == "export";
        let token = self.outline.tokens[name];
        let from = self.outline.tokens[first - usize::from(exported)].start;
        self.outline.declarations.push(Declaration {
            name: token.text(self.outline.source).to_owned(),
            role,
            start: token.start,
            end: token.end,
            from,
            to: token.end,
            scope: self.scope(),
            exported,
            parameters: Vec::new(),
            path: String::new(),
        });
        self.outline.declarations.len() - 1
    }

    fn scope(&self) -> usize {
        *self.open.last().unwrap_or(&0)
    }

    fn shape(&mut self) -> &mut Shape {
        let scope = self.scope();
        &mut self.outline.scopes[scope].shape
    }

    fn enter(&mut self, token: usize, shape: Shape) -> usize {
        let scope = Scope {
            start: self.outline.tokens[token].start,
            end: self.outline.source.len() + 1,
            parent: self.scope(),
            shape,
        };
        self.outline.scopes.push(scope);
        self.open.push(self.outline.scopes.len() - 1);
        self.scope()
    }

    fn leave(&mut self, end: usize) {
        if self.open.len() > 1 {
            let scope = self.scope();
            self.open.pop();
            self.outline.scopes[scope].end = end;
        }
    }

    fn symbol(&mut self, at: usize, symbol: u8) -> usize {
        let end = self.outline.tokens[at].end;
        match symbol {
            b'{' => self.open_brace(at),
            b'}' => self.close_brace(at, end),
            b'(' => {
                if let Shape::LoopHeader(depth) = self.shape() {
                    *depth += 1;
                }
            }
            b')' => self.close_parenthesis(),
            b';' => self.finish_loops(at, end),
            _ => {}
        }
        at + 1
    }

    fn open_brace(&mut self, at: usize) {
        if self.awaiting_body.take() == Some(self.scope()) {
            return;
        }
        let starts_statement = at == 0
            || self.outline.word(at - 1) == "else"
            || b"){};"
                .iter()
                .any(|symbol| self.outline.is_symbol(at - 1, *symbol));
        self.enter(
            at,
            if starts_statement {
                Shape::Block
            } else {
                Shape::MapLiteral
            },
        );
    }

    fn close_brace(&mut self, at: usize, end: usize) {
        // A loop without a finished body cannot outlive the block around it.
        while matches!(self.shape(), Shape::LoopHeader(_) | Shape::LoopBody) {
            self.leave(end);
        }
        let closed = *self.shape();
        if closed == Shape::Function {
            let start = self.outline.scopes[self.scope()].start;
            let owner = self.outline.declarations.iter_mut().rev();
            if let Some(item) = owner
                .filter(|item| item.role == Role::Function)
                .find(|item| item.end <= start)
            {
                item.to = end;
            }
        }
        self.leave(end);
        if closed == Shape::Block {
            self.finish_loops(at, end);
        }
    }

    fn close_parenthesis(&mut self) {
        let shape = self.shape();
        if let Shape::LoopHeader(depth) = shape {
            *depth = depth.saturating_sub(1);
            if *depth == 0 {
                *shape = Shape::LoopBody;
            }
        }
    }

    /// A finished statement also finishes the loops it is the body of, unless
    /// an `else` continues it.
    fn finish_loops(&mut self, at: usize, end: usize) {
        if self.outline.word(at + 1) == "else" {
            return;
        }
        while *self.shape() == Shape::LoopBody {
            self.leave(end);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolved(source: &str) -> Option<usize> {
        let offset = source.find('|').unwrap();
        let source = source.replace('|', "");
        let outline = Outline::new(&source);
        let index = outline.name_at(offset).unwrap();
        let found = outline.resolve(outline.word(index), offset);
        found.map(|item| item.start)
    }

    #[test]
    fn keywords_match_the_frontend() {
        let scanner = include_str!("frontend.rs");
        let list = scanner
            .split("for (i, w) in [")
            .nth(1)
            .and_then(|rest| rest.split(']').next())
            .unwrap();
        let mut expected: Vec<&str> = list.split('"').skip(1).step_by(2).collect();
        let mut actual = KEYWORDS.to_vec();
        expected.sort_unstable();
        actual.sort_unstable();
        assert_eq!(actual, expected);
    }

    #[test]
    fn literals_and_comments_are_not_names() {
        let source = "1.5e-3 2e 7.x \"a \\\" b\" // let c\n\"open\nend é";
        let tokens = tokenize(source);
        let words: Vec<&str> = tokens.iter().map(|t| t.text(source)).collect();
        assert_eq!(
            words,
            [
                "1.5e-3",
                "2",
                "e",
                "7",
                ".",
                "x",
                "\"a \\\" b\"",
                "// let c",
                "\"open",
                "end",
                "é"
            ]
        );
    }

    #[test]
    fn inner_bindings_shadow_outer_ones() {
        assert_eq!(resolved("let x = 1; { let x = 2; |x; }"), Some(17));
        assert_eq!(resolved("let x = 1; { let x = 2; } |x;"), Some(4));
        assert_eq!(resolved("let x = 1; { |x; let x = 2; }"), Some(4));
        assert_eq!(resolved("fn f(x) { return |x; } let x = 1;"), Some(5));
        assert_eq!(resolved("fn f(x) { } |x;"), None);
    }

    #[test]
    fn functions_see_later_declarations() {
        assert_eq!(resolved("fn main() { |later(); } fn later() {}"), Some(26));
        assert_eq!(resolved("|later(); fn later() {}"), None);
    }

    #[test]
    fn loop_bindings_end_with_the_loop() {
        let start = Some(9);
        assert_eq!(resolved("for (var i = 0; |i < 2; i = i + 1) {} "), start);
        assert_eq!(resolved("for (var i = 0; i < 2;) { print(|i); }"), start);
        assert_eq!(resolved("for (var i = 0; i < 2;) { print(i); } |i;"), None);
        assert_eq!(resolved("for (var i = 0; i < 2;) print(|i); i;"), start);
        assert_eq!(resolved("for (var i = 0; i < 2;) print(i); |i;"), None);
        assert_eq!(
            resolved("for (var i = 0;;) if (a) { b; } else { |i; } i;"),
            start
        );
        assert_eq!(resolved("for (var i = {1: 2}; f(i);) {|i;} i;"), start);
        assert_eq!(resolved("for (var i = 0;;) x = {1: 2}; |i;"), None);
    }

    #[test]
    fn members_belong_to_another_file() {
        let source = "import \"a.kn\" as a; let b = 1; a.b; b;";
        let outline = Outline::new(source);
        assert_eq!(outline.declarations[0].path, "a.kn");
        assert_eq!(outline.uses_of(&outline.declarations[1]).len(), 1);
    }

    #[test]
    fn unfinished_source_keeps_its_names() {
        for source in [
            "fn",
            "fn (",
            "fn f",
            "fn f(",
            "fn f(a, ",
            "fn f(a) {",
            "let",
            "let x",
            "for",
            "for (",
            "import",
            "import \"a",
            "}}}}",
            ")))",
            "\"",
            "\"\\",
            "export",
            "a.",
            ".",
            "for (var i = 0) } fn g() { for (",
        ] {
            let outline = Outline::new(source);
            for offset in 0..=source.len() {
                outline.name_at(offset);
                outline.is_prose(offset);
                outline.visible(offset);
            }
        }
        let outline = Outline::new("fn f(a, b) { let c = ");
        assert_eq!(outline.visible(21).len(), 4);
    }

    #[test]
    fn declarations_carry_ranges_and_notes() {
        let source = "// ====\n// File\n// ====\n\n// Adds.\n// Twice.\nexport fn add(a) { if (a) { } return a; }\nlet n = 1;";
        let outline = Outline::new(source);
        let add = &outline.declarations[0];
        assert!(add.exported);
        assert_eq!(add.parameters, ["a"]);
        assert_eq!(
            &source[add.from..add.to],
            "export fn add(a) { if (a) { } return a; }"
        );
        assert_eq!(outline.notes(add), "Adds.\nTwice.");
        let n = outline.declarations.last().unwrap();
        assert_eq!(&source[n.from..n.to], "let n = 1;");
        assert_eq!(outline.notes(n), "");
    }

    #[test]
    fn prose_is_recognised() {
        let source = "a \"b\" // c";
        let outline = Outline::new(source);
        assert!(!outline.is_prose(1));
        assert!(outline.is_prose(3));
        assert!(!outline.is_prose(5));
        assert!(outline.is_prose(source.len()));
    }
}
