//! ==========================================================================
//! KELORIN / Frontend
//!
//! File     : compiler/rust/frontend.rs
//! Purpose  : Tokenize UTF-8 source and emit deterministic format-4
//!            instructions.
//! Scope    : Independent, general-purpose Kelorin development.
//! Maintain : preserve byte-based source columns and isolated module
//!            graphs.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::program::*;
use std::path::{Path, PathBuf};
const END: u16 = 256;
const NAME: u16 = 257;
const INT: u16 = 258;
const TEXT: u16 = 259;
const FN: u16 = 260;
const LET: u16 = 261;
const VAR: u16 = 262;
const IF: u16 = 263;
const ELSE: u16 = 264;
const WHILE: u16 = 265;
const RETURN: u16 = 266;
const TRUE: u16 = 267;
const FALSE: u16 = 268;
const IMPORT: u16 = 269;
const AS: u16 = 270;
const EXPORT: u16 = 271;
const EQ: u16 = 272;
const NE: u16 = 273;
const LE: u16 = 274;
const GE: u16 = 275;
const AND: u16 = 276;
const OR: u16 = 277;
#[derive(Clone, Default)]
struct Token {
    kind: u16,
    text: String,
    line: u32,
    column: u32,
}
struct Scanner {
    source: Vec<u8>,
    cursor: usize,
    line: u32,
    column: u32,
    path: String,
}
impl Scanner {
    fn at(&self, offset: usize) -> u8 {
        self.source.get(self.cursor + offset).copied().unwrap_or(0)
    }
    fn step(&mut self) -> u8 {
        let b = self.at(0);
        self.cursor += 1;
        if b == b'\n' {
            self.line += 1;
            self.column = 1
        } else {
            self.column += 1
        }
        b
    }
    fn error(&self, t: &Token, m: &str) -> Diagnostic {
        Diagnostic::new(&self.path, t.line, t.column, m)
    }
    fn scan(&mut self) -> Outcome<Token> {
        loop {
            while matches!(self.at(0), b' ' | b'\n' | b'\r' | b'\t') {
                self.step();
            }
            if self.at(0) != b'/' || self.at(1) != b'/' {
                break;
            }
            while self.at(0) != 0 && self.at(0) != b'\n' {
                self.step();
            }
        }
        let mut t = Token {
            kind: END,
            text: String::new(),
            line: self.line,
            column: self.column,
        };
        let start = self.cursor;
        let c = self.at(0);
        if c == 0 {
            return Ok(t);
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            while self.at(0).is_ascii_alphanumeric() || self.at(0) == b'_' {
                self.step();
            }
            t.kind = NAME;
            t.text = self.copy(start, &t)?;
            for (i, w) in [
                "fn", "let", "var", "if", "else", "while", "return", "true", "false", "import",
                "as", "export",
            ]
            .iter()
            .enumerate()
            {
                if &t.text == w {
                    t.kind = FN + i as u16;
                }
            }
            return Ok(t);
        }
        if c.is_ascii_digit() {
            while self.at(0).is_ascii_digit() {
                self.step();
            }
            t.kind = INT;
            t.text = self.copy(start, &t)?;
            return Ok(t);
        }
        if c == b'"' {
            self.step();
            let begin = self.cursor;
            let mut data = Vec::new();
            while self.at(0) != 0 && self.at(0) != b'"' {
                let mut b = self.step();
                if b == b'\n' || b == b'\r' {
                    return Err(self.error(&t, "string contains an unescaped line break"));
                }
                if b == b'\\' {
                    if self.at(0) == 0 {
                        return Err(self.error(&t, "unterminated escape sequence"));
                    }
                    b = match self.step() {
                        b'n' => b'\n',
                        b'r' => b'\r',
                        b't' => b'\t',
                        b'\\' => b'\\',
                        b'"' => b'"',
                        _ => return Err(self.error(&t, "unknown string escape")),
                    };
                }
                if self.cursor - begin > TEXT_LIMIT {
                    return Err(self.error(&t, "string length limit exceeded"));
                }
                data.push(b);
            }
            if self.at(0) == 0 {
                return Err(self.error(&t, "unterminated string"));
            }
            self.step();
            t.kind = TEXT;
            t.text = String::from_utf8(data).map_err(|_| self.error(&t, "invalid UTF-8 text"))?;
            return Ok(t);
        }
        self.step();
        t.kind = c as u16;
        if self.at(0) == b'=' {
            if let Some(k) = match c {
                b'=' => Some(EQ),
                b'!' => Some(NE),
                b'<' => Some(LE),
                b'>' => Some(GE),
                _ => None,
            } {
                t.kind = k;
                self.step();
            }
        } else if c == b'&' && self.at(0) == b'&' {
            self.step();
            t.kind = AND
        } else if c == b'|' && self.at(0) == b'|' {
            self.step();
            t.kind = OR
        }
        if t.kind < 256 && !b"(){}[];,.+-*/%!<>=".contains(&c) {
            return Err(self.error(&t, "unexpected character"));
        }
        Ok(t)
    }
    fn copy(&self, start: usize, t: &Token) -> Outcome<String> {
        if self.cursor - start > TEXT_LIMIT {
            return Err(self.error(t, "token length limit exceeded"));
        }
        Ok(String::from_utf8_lossy(&self.source[start..self.cursor]).into_owned())
    }
}
struct Context {
    program: Program,
    state: Vec<u8>,
    budget: Budget,
    bundle: Option<&'static [(&'static str, &'static str)]>,
}
struct Parser<'a> {
    ctx: &'a mut Context,
    scanner: Scanner,
    current: Token,
    next: Token,
    module: usize,
    depth: usize,
    functions: usize,
}
impl<'a> Parser<'a> {
    fn error(&self, t: &Token, m: impl Into<String>) -> Diagnostic {
        Diagnostic::new(&self.scanner.path, t.line, t.column, m)
    }
    fn advance(&mut self) -> Outcome<Token> {
        let scanned = self.scanner.scan()?;
        let old = std::mem::replace(
            &mut self.current,
            std::mem::replace(&mut self.next, scanned),
        );
        Ok(old)
    }
    fn matches(&mut self, k: u16) -> Outcome<bool> {
        if self.current.kind != k {
            return Ok(false);
        }
        self.advance()?;
        Ok(true)
    }
    fn expect(&mut self, k: u16, m: &str) -> Outcome<Token> {
        if self.current.kind != k {
            return Err(self.error(&self.current, m));
        }
        self.advance()
    }
    fn enter(&mut self) -> Outcome<()> {
        self.depth += 1;
        if self.depth > 256 {
            Err(self.error(&self.current, "syntax nesting limit exceeded"))
        } else {
            Ok(())
        }
    }
    fn constant(&mut self, s: &str) -> Outcome<usize> {
        if let Some(i) = self.ctx.program.constants.iter().position(|x| x == s) {
            return Ok(i);
        }
        if self.ctx.program.constants.len() == 16384 {
            return Err(self.error(&self.current, "constant limit exceeded"));
        }
        self.ctx
            .budget
            .charge(s.len() + 32, &self.error(&self.current, ""))?;
        let i = self.ctx.program.constants.len();
        self.ctx.program.constants.push(s.into());
        Ok(i)
    }
    fn emit(&mut self, op: Op, operand: usize, t: &Token) -> Outcome<usize> {
        let p = &mut self.ctx.program;
        if p.code.len() == 65536 {
            return Err(self.error(t, "instruction limit exceeded"));
        }
        let at = p.code.len();
        p.code.push(Instruction {
            op,
            operand,
            line: t.line,
            column: t.column,
            module: self.module,
        });
        Ok(at)
    }
    fn named(&mut self, op: Op, s: &str, t: &Token) -> Outcome<usize> {
        let id = self.constant(s)?;
        self.emit(op, id, t)
    }
    fn patch(&mut self, at: usize) {
        self.ctx.program.code[at].operand = self.ctx.program.code.len();
    }
    fn primary(&mut self) -> Outcome<()> {
        let t = self.advance()?;
        match t.kind {
            INT => {
                t.text
                    .parse::<i64>()
                    .map_err(|_| self.error(&t, "integer literal out of range"))?;
                self.named(Op::Int, &t.text, &t)?;
            }
            TEXT => {
                self.named(Op::Text, &t.text, &t)?;
            }
            TRUE => {
                self.emit(Op::True, 0, &t)?;
            }
            FALSE => {
                self.emit(Op::False, 0, &t)?;
            }
            NAME => {
                self.named(Op::Load, &t.text, &t)?;
            }
            91 => {
                let mut count = 0;
                if self.current.kind != 93 {
                    loop {
                        if count == 256 {
                            return Err(self.error(&t, "list literal limit exceeded"));
                        }
                        count += 1;
                        self.expression()?;
                        if !self.matches(44)? {
                            break;
                        }
                    }
                }
                self.expect(93, "expected ']' after list elements")?;
                self.emit(Op::List, count, &t)?;
            }
            40 => {
                self.expression()?;
                self.expect(41, "expected ')' after expression")?;
            }
            _ => return Err(self.error(&t, "expected an expression")),
        }
        while matches!(self.current.kind, 40 | 46 | 91) {
            if self.current.kind == 91 {
                let at = self.advance()?;
                self.expression()?;
                self.expect(93, "expected ']' after index")?;
                self.emit(Op::Index, 0, &at)?;
                continue;
            }
            if self.matches(46)? {
                let member = self.expect(NAME, "expected member name after '.'")?;
                self.named(Op::Member, &member.text, &member)?;
                continue;
            }
            self.advance()?;
            let mut count = 0;
            if self.current.kind != 41 {
                loop {
                    if count == 64 {
                        return Err(self.error(&t, "argument limit exceeded"));
                    }
                    count += 1;
                    self.expression()?;
                    if !self.matches(44)? {
                        break;
                    }
                }
            }
            self.expect(41, "expected ')' after arguments")?;
            self.emit(Op::Call, count, &t)?;
        }
        Ok(())
    }
    fn unary(&mut self) -> Outcome<()> {
        self.enter()?;
        if matches!(self.current.kind, 45 | 33) {
            let t = self.advance()?;
            if t.kind == 45
                && self.current.kind == INT
                && self.current.text == "9223372036854775808"
            {
                self.advance()?;
                self.named(Op::Int, "-9223372036854775808", &t)?;
            } else {
                self.unary()?;
                self.emit(if t.kind == 45 { Op::Neg } else { Op::Not }, 0, &t)?;
            }
        } else {
            self.primary()?
        }
        self.depth -= 1;
        Ok(())
    }
    fn binary(&mut self, level: u16) -> Outcome<()> {
        self.enter()?;
        self.unary()?;
        while precedence(self.current.kind) >= level {
            let t = self.advance()?;
            let rank = precedence(t.kind);
            if t.kind == AND || t.kind == OR {
                let j = self.emit(if t.kind == AND { Op::And } else { Op::Or }, 0, &t)?;
                self.binary(rank + 1)?;
                self.emit(Op::Boolean, 0, &t)?;
                self.patch(j);
                continue;
            }
            self.binary(rank + 1)?;
            let op = match t.kind {
                43 => Op::Add,
                45 => Op::Sub,
                42 => Op::Mul,
                47 => Op::Div,
                37 => Op::Mod,
                EQ => Op::Eq,
                NE => Op::Ne,
                60 => Op::Lt,
                62 => Op::Gt,
                LE => Op::Le,
                GE => Op::Ge,
                _ => return Err(self.error(&t, "invalid operator")),
            };
            self.emit(op, 0, &t)?;
        }
        self.depth -= 1;
        Ok(())
    }
    fn expression(&mut self) -> Outcome<()> {
        self.enter()?;
        if self.current.kind == NAME && self.next.kind == 61 {
            let t = self.advance()?;
            self.advance()?;
            self.expression()?;
            self.named(Op::Set, &t.text, &t)?;
        } else {
            self.binary(1)?
        }
        self.depth -= 1;
        Ok(())
    }
    fn block(&mut self, scoped: bool) -> Outcome<()> {
        let t = self.expect(123, "expected '{'")?;
        if scoped {
            self.emit(Op::Enter, 0, &t)?;
        }
        while self.current.kind != 125 && self.current.kind != END {
            self.declaration()?
        }
        let t = self.expect(125, "expected '}' after block")?;
        if scoped {
            self.emit(Op::Leave, 0, &t)?;
        }
        Ok(())
    }
    fn statement(&mut self) -> Outcome<()> {
        let t = self.current.clone();
        if t.kind == 123 {
            return self.block(true);
        }
        if self.matches(59)? {
            return Ok(());
        }
        if self.matches(IF)? {
            self.expect(40, "expected '(' after if")?;
            self.expression()?;
            self.expect(41, "expected ')' after condition")?;
            let no = self.emit(Op::JumpFalse, 0, &t)?;
            self.declaration()?;
            let end = self.emit(Op::Jump, 0, &t)?;
            self.patch(no);
            if self.matches(ELSE)? {
                self.declaration()?
            }
            self.patch(end);
            return Ok(());
        }
        if self.matches(WHILE)? {
            let start = self.ctx.program.code.len();
            self.expect(40, "expected '(' after while")?;
            self.expression()?;
            self.expect(41, "expected ')' after condition")?;
            let end = self.emit(Op::JumpFalse, 0, &t)?;
            self.declaration()?;
            self.emit(Op::Jump, start, &t)?;
            self.patch(end);
            return Ok(());
        }
        if self.matches(RETURN)? {
            if self.functions == 0 {
                return Err(self.error(&t, "return used outside a function"));
            }
            if self.current.kind == 59 {
                self.emit(Op::Unit, 0, &t)?;
            } else {
                self.expression()?
            }
            self.expect(59, "expected ';' after return")?;
            self.emit(Op::Return, 0, &t)?;
            return Ok(());
        }
        self.expression()?;
        self.expect(59, "expected ';' after expression")?;
        self.emit(Op::Pop, 0, &t)?;
        Ok(())
    }
    fn declaration(&mut self) -> Outcome<()> {
        self.enter()?;
        let mut t = self.current.clone();
        let exported = self.matches(EXPORT)?;
        let exported_name = self.next.clone();
        if exported {
            if self.depth != 1 {
                return Err(self.error(&t, "export is only allowed at module top level"));
            }
            if !matches!(self.current.kind, FN | LET | VAR) {
                return Err(self.error(&t, "export requires fn, let, or var"));
            }
            t = self.current.clone();
        }
        if self.matches(IMPORT)? {
            if self.depth != 1 {
                return Err(self.error(&t, "import is only allowed at module top level"));
            }
            let path = self.expect(TEXT, "expected quoted module path")?;
            self.expect(AS, "expected 'as' after module path")?;
            let name = self.expect(NAME, "expected module alias")?;
            self.expect(59, "expected ';' after import")?;
            let id = self.import(&path)?;
            self.emit(Op::Import, id, &path)?;
            self.named(Op::Let, &name.text, &name)?;
        } else if self.matches(FN)? {
            let name = self.expect(NAME, "expected function name")?;
            if self.ctx.program.functions.len() == 1024 {
                return Err(self.error(&t, "function limit exceeded"));
            }
            let index = self.ctx.program.functions.len();
            let id = self.constant(&name.text)?;
            self.ctx.program.functions.push(Function {
                name: id,
                ..Function::default()
            });
            self.expect(40, "expected '(' after function name")?;
            if self.current.kind != 41 {
                loop {
                    let param = self.expect(NAME, "expected parameter name")?;
                    if self.ctx.program.functions[index].parameters.len() == 64 {
                        return Err(self.error(&param, "parameter limit exceeded"));
                    }
                    let id = self.constant(&param.text)?;
                    if self.ctx.program.functions[index].parameters.contains(&id) {
                        return Err(self.error(&param, "duplicate parameter"));
                    }
                    self.ctx.program.functions[index].parameters.push(id);
                    if !self.matches(44)? {
                        break;
                    }
                }
            }
            self.expect(41, "expected ')' after parameters")?;
            self.emit(Op::Function, index, &name)?;
            let skip = self.emit(Op::Jump, 0, &t)?;
            self.ctx.program.functions[index].entry = self.ctx.program.code.len();
            self.functions += 1;
            self.block(false)?;
            self.functions -= 1;
            self.emit(Op::Unit, 0, &t)?;
            self.emit(Op::Return, 0, &t)?;
            self.patch(skip);
        } else if t.kind == LET || t.kind == VAR {
            self.advance()?;
            let name = self.expect(NAME, "expected binding name")?;
            if self.matches(61)? {
                self.expression()?
            } else {
                self.emit(Op::Unit, 0, &t)?;
            }
            self.expect(59, "expected ';' after binding")?;
            self.named(
                if t.kind == LET { Op::Let } else { Op::Var },
                &name.text,
                &name,
            )?;
        } else {
            self.statement()?
        }
        if exported {
            self.named(Op::Export, &exported_name.text, &exported_name)?;
        }
        self.depth -= 1;
        Ok(())
    }
    fn import(&mut self, t: &Token) -> Outcome<usize> {
        let path = &t.text;
        if path.len() < 4
            || !path.ends_with(".kn")
            || path.starts_with('/')
            || path.contains(['\\', ':', '\n', '\r'])
        {
            return Err(self
                .error(t, "module path must be relative, use '/', and end in .kn")
                .with_code("import_path")
                .with_span(t.line, t.column + t.text.len() as u32));
        }
        let joined = Path::new(&self.scanner.path)
            .parent()
            .unwrap_or(Path::new("."))
            .join(path);
        let resolved = if self.ctx.bundle.is_some() {
            PathBuf::from(path)
        } else {
            std::fs::canonicalize(&joined).map_err(|e| {
                self.error(
                    t,
                    format!("cannot resolve module '{}': {e}", joined.display()),
                )
                .with_code("import_resolve")
                .with_span(t.line, t.column + t.text.len() as u32)
            })?
        };
        let name = path_text(&resolved).map_err(|m| {
            self.error(t, m)
                .with_code("import_path")
                .with_span(t.line, t.column + t.text.len() as u32)
        })?;
        if let Some(i) = self
            .ctx
            .program
            .modules
            .iter()
            .position(|m| self.ctx.program.constants[m.path] == name)
        {
            if self.ctx.state[i] == 1 {
                return Err(self
                    .error(t, format!("cyclic import of '{}'", t.text))
                    .with_code("import_cycle")
                    .with_span(t.line, t.column + t.text.len() as u32));
            }
            return Ok(i);
        }
        if self.ctx.program.modules.len() == 64 {
            return Err(self
                .error(t, "module limit exceeded")
                .with_code("import_limit")
                .with_span(t.line, t.column + t.text.len() as u32));
        }
        let index = self.ctx.program.modules.len();
        let id = self.constant(&name)?;
        self.ctx.program.modules.push(Module { path: id, entry: 0 });
        self.ctx.state.push(0);
        let skip = self.emit(Op::Jump, 0, t)?;
        let source = if let Some(bundle) = self.ctx.bundle {
            bundle
                .iter()
                .find(|(path, _)| *path == name)
                .map(|(_, source)| (*source).to_owned())
                .ok_or_else(|| self.error(t, "embedded compiler module is not available"))?
        } else {
            read_source(&resolved)?
        };
        compile_module(self.ctx, index, name, source)?;
        self.patch(skip);
        Ok(index)
    }
}
fn precedence(k: u16) -> u16 {
    match k {
        OR => 1,
        AND => 2,
        EQ | NE => 3,
        60 | 62 | LE | GE => 4,
        43 | 45 => 5,
        42 | 47 | 37 => 6,
        _ => 0,
    }
}
fn path_text(path: &Path) -> Result<String, &'static str> {
    let s = path.to_str().ok_or("module path must be UTF-8")?;
    if s.len() > TEXT_LIMIT {
        return Err("token length limit exceeded");
    }
    Ok(s.into())
}
fn compile_module(ctx: &mut Context, module: usize, path: String, source: String) -> Outcome<()> {
    ctx.budget
        .charge(source.len() + 2, &Diagnostic::new(&path, 1, 1, ""))?;
    ctx.program.modules[module].entry = ctx.program.code.len();
    ctx.state[module] = 1;
    let mut scanner = Scanner {
        source: source.into_bytes(),
        cursor: 0,
        line: 1,
        column: 1,
        path,
    };
    let current = scanner.scan()?;
    let next = scanner.scan()?;
    let mut p = Parser {
        ctx,
        scanner,
        current,
        next,
        module,
        depth: 0,
        functions: 0,
    };
    while p.current.kind != END {
        p.declaration()?
    }
    let end = p.current.clone();
    p.emit(Op::Halt, 0, &end)?;
    p.ctx.state[module] = 2;
    Ok(())
}
pub fn compile(path: &Path) -> Outcome<Program> {
    let source = read_source(path)?;
    let resolved: PathBuf = std::fs::canonicalize(path).map_err(|e| {
        Diagnostic::new(
            &path.to_string_lossy(),
            1,
            1,
            format!("cannot resolve module: {e}"),
        )
    })?;
    let name =
        path_text(&resolved).map_err(|m| Diagnostic::new(&path.to_string_lossy(), 1, 1, m))?;
    let mut ctx = Context {
        program: Program::default(),
        state: vec![0],
        budget: Budget::default(),
        bundle: None,
    };
    ctx.program.constants.push(name.clone());
    ctx.program.modules.push(Module { path: 0, entry: 0 });
    compile_module(&mut ctx, 0, name, source)?;
    Ok(ctx.program)
}

// Trusted compiler imports resolve only within the fixed embedded source bundle.
// A missing component never falls back to a file from the current directory.

pub fn compile_bundle(
    bundle: &'static [(&'static str, &'static str)],
    entry: &str,
) -> Outcome<Program> {
    let source = bundle
        .iter()
        .find(|(path, _)| *path == entry)
        .ok_or_else(|| Diagnostic::new(entry, 1, 1, "embedded entry is not available"))?
        .1;
    let mut ctx = Context {
        program: Program::default(),
        state: vec![0],
        budget: Budget::default(),
        bundle: Some(bundle),
    };
    ctx.program.constants.push(entry.to_owned());
    ctx.program.modules.push(Module { path: 0, entry: 0 });
    compile_module(&mut ctx, 0, entry.to_owned(), source.to_owned())?;
    Ok(ctx.program)
}

#[cfg(test)]
mod lexical_acceptance {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};
    fn quoted(s: &str) -> String {
        format!(
            "\"{}\"",
            s.replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
                .replace('\r', "\\r")
                .replace('\t', "\\t")
        )
    }
    #[test]
    fn kelorin_authored_scanner_matches_native_tokens() {
        let folder = std::env::temp_dir().join(format!(
            "kelorin-lexer-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&folder).unwrap();
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(folder.clone());
        std::fs::write(
            folder.join("lexer.kn"),
            include_str!("../selfhost/lexer.kn"),
        )
        .unwrap();
        std::fs::write(
            folder.join("diagnostics.kn"),
            include_str!("../selfhost/diagnostics.kn"),
        )
        .unwrap();
        std::fs::write(
            folder.join("capacity.kn"),
            include_str!("../selfhost/capacity.kn"),
        )
        .unwrap();
        let cases = [
            "",
            "// comment\r\n _value123 = 42;",
            "fn let var if else while return true false import as export",
            "== != <= >= && || (){}[];,.+-*/%!<>=",
            "\"世界😀\\n\\t\\r\\\\\\\"\"",
            "fn main(){let x=[1,2]; print(x[0]);}",
            "import \"a.kn\" as a; export let b = a.value;",
            "-9223372036854775808",
            "\tname\r\nnext",
            "\"first\"+\"second\" // final",
        ];
        for (case, source) in cases.iter().enumerate() {
            let mut scanner = Scanner {
                source: source.as_bytes().to_vec(),
                cursor: 0,
                line: 1,
                column: 1,
                path: "probe.kn".into(),
            };
            let mut expected = Vec::new();
            loop {
                let t = scanner.scan().unwrap();
                let end = t.kind == END;
                expected.push(t);
                if end {
                    break;
                }
            }
            let mut script=format!("import \"lexer.kn\" as lexer; fn main(){{let tokens=result_value(lexer.tokenize({})); assert(length(tokens)=={});",quoted(source),expected.len());
            for (i, t) in expected.iter().enumerate() {
                let kind = match t.kind {
                    END => "end".to_owned(),
                    NAME => "name".to_owned(),
                    INT => "integer".to_owned(),
                    TEXT => "text".to_owned(),
                    FN..=EXPORT => t.text.clone(),
                    EQ => "==".into(),
                    NE => "!=".into(),
                    LE => "<=".into(),
                    GE => ">=".into(),
                    AND => "&&".into(),
                    OR => "||".into(),
                    n => (n as u8 as char).to_string(),
                };
                let text = if t.kind < 256 || t.kind >= EQ {
                    kind.clone()
                } else {
                    t.text.clone()
                };
                script.push_str(&format!("assert(tokens[{i}][\"kind\"]=={});assert(tokens[{i}][\"text\"]=={});assert(tokens[{i}][\"line\"]=={});assert(tokens[{i}][\"column\"]=={});",quoted(&kind),quoted(&text),t.line,t.column));
            }
            script.push('}');
            let file = folder.join(format!("probe-{case}.kn"));
            std::fs::write(&file, script).unwrap();
            crate::runtime::run(&compile(&file).unwrap()).unwrap();
        }
    }
}
