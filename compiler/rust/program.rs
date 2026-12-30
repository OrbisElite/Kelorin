//! ==========================================================================
//! KELORIN / Program
//!
//! File     : compiler/rust/program.rs
//! Purpose  : Preserve format 4 while checking every serialized reference.
//! Scope    : Independent, general-purpose Kelorin development.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use std::{
    fmt,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
};
/// Source literals and serialized constants share one bound.
pub const LITERAL_LIMIT: usize = 65536;
pub const PROJECT_PATH_LIMIT: usize = 65536;
/// Compilation runs embedded programs under small, deterministic value limits.
pub const EMBEDDED_TEXT_LIMIT: usize = 65536;
pub const EMBEDDED_COLLECTION_LIMIT: usize = 65536;
/// Limits for values in running programs; native output applies the same ones.
pub const APPLICATION_TEXT_LIMIT: usize = 64 * 1024 * 1024;
pub const APPLICATION_COLLECTION_LIMIT: usize = 16 * 1024 * 1024;
/// Largest request for one standard input or socket read.
pub const HOST_READ_LIMIT: usize = 1024 * 1024;

pub enum FloatError {
    Syntax,
    Range,
}

/// Read `-`? digits (`.` digits)? (`e` sign? digits)?. The host parser alone
/// would also accept infinities, NaN, a leading `+`, and missing digits.
pub fn parse_float(text: &str) -> Result<f64, FloatError> {
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let body = text.strip_prefix('-').unwrap_or(text);
    let (number, exponent) = match body.split_once(['e', 'E']) {
        Some((number, exponent)) => (
            number,
            exponent.strip_prefix(['+', '-']).unwrap_or(exponent),
        ),
        None => (body, "0"),
    };
    let (whole, fraction) = number.split_once('.').unwrap_or((number, "0"));
    if !digits(whole) || !digits(fraction) || !digits(exponent) {
        return Err(FloatError::Syntax);
    }
    match text.parse::<f64>() {
        Ok(value) if value.is_finite() => Ok(value),
        Ok(_) => Err(FloatError::Range),
        Err(_) => Err(FloatError::Syntax),
    }
}

/// Write the fewest correctly rounded digits that read back as the same value.
/// Native output applies the same rule, so every path prints identical text.
pub fn float_text(value: f64) -> String {
    let shortest = format!("{value:e}");
    let mantissa = shortest.split('e').next().unwrap_or(&shortest);
    let mut precision = mantissa.bytes().filter(u8::is_ascii_digit).count() - 1;
    let mut text = format!("{value:.precision$e}");
    while text.parse::<f64>() != Ok(value) && precision < 16 {
        precision += 1;
        text = format!("{value:.precision$e}");
    }
    let exponent: i32 = text
        .split_once('e')
        .and_then(|(_, digits)| digits.parse().ok())
        .unwrap_or(0);
    if !(-4..16).contains(&exponent) {
        return text;
    }
    let places = (precision as i32 - exponent).max(1) as usize;
    format!("{value:.places$}")
}
pub const SOURCE_LIMIT: usize = 4 * 1024 * 1024;
pub const MEMORY_LIMIT: usize = 128 * 1024 * 1024;
pub const MEMORY_LIMIT_MESSAGE: &str = "bootstrap memory limit exceeded";
pub type Outcome<T> = Result<T, Diagnostic>;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
}
impl Severity {
    fn label(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}
#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub severity: Severity,
    pub path: String,
    pub line: u32,
    pub column: u32,
    pub message: String,
    /// Stable machine code when known (parser/native/runtime).
    pub code: Option<String>,
    pub end_line: u32,
    pub end_column: u32,
    /// Additional diagnostics aggregated into one CLI failure (project check, etc.).
    pub related: Vec<Diagnostic>,
}
impl Diagnostic {
    pub fn new(path: &str, line: u32, column: u32, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            path: path.into(),
            line,
            column,
            message: message.into(),
            code: None,
            end_line: line,
            end_column: column,
            related: Vec::new(),
        }
    }

    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    pub fn with_span(mut self, end_line: u32, end_column: u32) -> Self {
        self.end_line = if end_line == 0 { self.line } else { end_line };
        self.end_column = if end_column == 0 {
            self.column
        } else {
            end_column
        };
        self
    }

    pub fn with_severity(mut self, severity: Severity) -> Self {
        self.severity = severity;
        self
    }

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    /// Combine findings into one object. A single finding stays unchanged.
    pub fn aggregate(mut findings: Vec<Diagnostic>) -> Option<Self> {
        if findings.len() < 2 {
            return findings.pop();
        }
        let errors = findings.iter().filter(|item| item.is_error()).count();
        let warnings = findings.len() - errors;
        let (severity, message) = match (errors, warnings) {
            (0, _) => (Severity::Warning, format!("{warnings} warnings")),
            (_, 0) => (Severity::Error, format!("{errors} diagnostic failures")),
            _ => (
                Severity::Error,
                format!("{errors} diagnostic failures, {warnings} warnings"),
            ),
        };
        let mut result = Self::new("kelorin", 1, 1, message)
            .with_code("diagnostic_aggregate")
            .with_severity(severity);
        result.related = findings;
        Some(result)
    }

    /// NDJSON / structured CLI object (one diagnostic).
    pub fn to_json(&self) -> String {
        let code = self
            .code
            .as_deref()
            .map(|c| format!("\"{}\"", json_escape(c)))
            .unwrap_or_else(|| "null".into());
        let related = if self.related.is_empty() {
            String::new()
        } else {
            let body = self
                .related
                .iter()
                .map(Diagnostic::to_json)
                .collect::<Vec<_>>()
                .join(",");
            format!(",\"related\":[{body}]")
        };
        format!(
            "{{\"schema\":1,\"severity\":\"{}\",\"path\":\"{}\",\"line\":{},\"column\":{},\"end_line\":{},\"end_column\":{},\"code\":{},\"message\":\"{}\"{related}}}",
            self.severity.label(),
            json_escape(&self.path),
            self.line,
            self.column,
            self.end_line,
            self.end_column,
            code,
            json_escape(&self.message)
        )
    }
}

fn json_escape(value: &str) -> String {
    let mut out = String::new();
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
    out
}
impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{}: {}: {}",
            self.path,
            self.line,
            self.column,
            self.severity.label(),
            self.message
        )
    }
}
pub struct Budget {
    used: usize,
    limit: usize,
}
impl Default for Budget {
    fn default() -> Self {
        Self {
            used: 0,
            limit: MEMORY_LIMIT,
        }
    }
}
impl Budget {
    pub(crate) fn compiler() -> Self {
        Self {
            used: 0,
            limit: 512 * 1024 * 1024,
        }
    }

    pub(crate) fn with_limit(limit: usize) -> Self {
        Self { used: 0, limit }
    }

    pub(crate) fn used(&self) -> usize {
        self.used
    }

    pub(crate) fn limit(&self) -> usize {
        self.limit
    }

    // A completed collection replaces the ledger with measured live storage.
    pub(crate) fn recount(&mut self, live: usize) {
        self.used = live;
    }

    // Reserve without building a diagnostic on the successful path.
    pub(crate) fn reserve(&mut self, bytes: usize) -> bool {
        match self.used.checked_add(bytes).filter(|n| *n <= self.limit) {
            Some(used) => {
                self.used = used;
                true
            }
            None => false,
        }
    }

    // Release only charges owned by storage that has actually been dropped.
    pub(crate) fn release(&mut self, bytes: usize) {
        self.used = self
            .used
            .checked_sub(bytes)
            .expect("balanced memory charges");
    }

    pub fn charge(&mut self, bytes: usize, at: &Diagnostic) -> Outcome<()> {
        if self.reserve(bytes) {
            Ok(())
        } else {
            Err(Diagnostic::new(
                &at.path,
                at.line,
                at.column,
                MEMORY_LIMIT_MESSAGE,
            ))
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Op {
    Int,
    Text,
    True,
    False,
    Unit,
    Load,
    Let,
    Var,
    Set,
    Pop,
    Enter,
    Leave,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Neg,
    Not,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Boolean,
    Jump,
    JumpFalse,
    And,
    Or,
    Function,
    Call,
    Return,
    Halt,
    Import,
    Member,
    Export,
    List,
    Index,
    Map,
    Float,
}
impl Op {
    fn from(n: u32) -> Option<Self> {
        const OPS: [Op; 41] = [
            Op::Int,
            Op::Text,
            Op::True,
            Op::False,
            Op::Unit,
            Op::Load,
            Op::Let,
            Op::Var,
            Op::Set,
            Op::Pop,
            Op::Enter,
            Op::Leave,
            Op::Add,
            Op::Sub,
            Op::Mul,
            Op::Div,
            Op::Mod,
            Op::Neg,
            Op::Not,
            Op::Eq,
            Op::Ne,
            Op::Lt,
            Op::Le,
            Op::Gt,
            Op::Ge,
            Op::Boolean,
            Op::Jump,
            Op::JumpFalse,
            Op::And,
            Op::Or,
            Op::Function,
            Op::Call,
            Op::Return,
            Op::Halt,
            Op::Import,
            Op::Member,
            Op::Export,
            Op::List,
            Op::Index,
            Op::Map,
            Op::Float,
        ];
        OPS.get(n as usize).copied()
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Instruction {
    pub op: Op,
    pub operand: usize,
    pub line: u32,
    pub column: u32,
    pub module: usize,
}
#[derive(Default, Debug)]
pub struct Function {
    pub name: usize,
    pub parameters: Vec<usize>,
    pub entry: usize,
}
#[derive(Default, Debug)]
pub struct Module {
    pub path: usize,
    pub entry: usize,
}
#[derive(Default, Debug)]
pub struct Program {
    pub constants: Vec<String>,
    pub modules: Vec<Module>,
    pub functions: Vec<Function>,
    pub code: Vec<Instruction>,
}
pub fn valid_text(bytes: &[u8]) -> bool {
    !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok()
}
/// Open without blocking on raced FIFO paths on explicitly supported Unix hosts.
pub fn open_read_nonblocking(path: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(0x800);
    }
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(0x4);
    }
    options.open(path)
}

pub fn open_input(path: &Path, kind: &str) -> Outcome<File> {
    let name = path.to_string_lossy();
    let error = |message| Diagnostic::new(&name, 1, 1, message);
    let before = fs::metadata(path).map_err(|e| error(format!("cannot open {kind}: {e}")))?;
    if !before.is_file() {
        return Err(error(format!("{kind} must be a regular file")));
    }
    let file =
        open_read_nonblocking(path).map_err(|e| error(format!("cannot open {kind}: {e}")))?;
    if !file
        .metadata()
        .map_err(|e| error(format!("cannot inspect {kind}: {e}")))?
        .is_file()
    {
        return Err(error(format!("{kind} must be a regular file")));
    }
    Ok(file)
}

pub fn read_source(path: &Path) -> Outcome<String> {
    let name = path.to_string_lossy();
    let error = |m: String| Diagnostic::new(&name, 1, 1, m);
    let mut f = open_input(path, "source")?;
    let meta = f
        .metadata()
        .map_err(|_| error("source must be a seekable file".into()))?;
    if !meta.is_file() || meta.len() > SOURCE_LIMIT as u64 {
        return Err(error("source unreadable or larger than 4 MiB".into()));
    }
    let mut data = Vec::with_capacity(meta.len() as usize + 1);
    (&mut f)
        .take(meta.len() + 1)
        .read_to_end(&mut data)
        .map_err(|_| error("source changed or could not be read completely".into()))?;
    if data.len() as u64 != meta.len() {
        return Err(error(
            "source changed or could not be read completely".into(),
        ));
    }
    if !valid_text(&data) {
        return Err(error("source must be UTF-8 without NUL bytes".into()));
    }
    String::from_utf8(data).map_err(|_| error("source must be UTF-8 without NUL bytes".into()))
}
impl Program {
    pub fn save(&self, w: &mut impl Write) -> std::io::Result<()> {
        fn n(w: &mut impl Write, v: usize) -> std::io::Result<()> {
            w.write_all(&(v as u32).to_le_bytes())
        }
        w.write_all(crate::identity::BYTECODE_MAGIC)?;
        n(w, self.constants.len())?;
        for text in &self.constants {
            n(w, text.len())?;
            w.write_all(text.as_bytes())?;
        }
        n(w, self.modules.len())?;
        for m in &self.modules {
            n(w, m.path)?;
            n(w, m.entry)?;
        }
        n(w, self.functions.len())?;
        for f in &self.functions {
            n(w, f.name)?;
            n(w, f.parameters.len())?;
            n(w, f.entry)?;
            for p in &f.parameters {
                n(w, *p)?;
            }
        }
        n(w, self.code.len())?;
        for i in &self.code {
            n(w, i.op as usize)?;
            n(w, i.operand)?;
            n(w, i.line as usize)?;
            n(w, i.column as usize)?;
            n(w, i.module)?;
        }
        w.flush()
    }
    pub fn load(r: &mut impl Read, path: &str) -> Outcome<Self> {
        let error = |m: &str| Diagnostic::new(path, 1, 1, m);
        fn n(r: &mut impl Read, path: &str) -> Outcome<usize> {
            let mut b = [0; 4];
            r.read_exact(&mut b)
                .map_err(|_| Diagnostic::new(path, 1, 1, "truncated bytecode"))?;
            Ok(u32::from_le_bytes(b) as usize)
        }
        let mut magic = [0; 8];
        if r.read_exact(&mut magic).is_err() || &magic != crate::identity::BYTECODE_MAGIC {
            return Err(error("unsupported bytecode; compile source again"));
        }
        let mut p = Self::default();
        let mut budget = Budget::default();
        let count = n(r, path)?;
        if count > 16384 {
            return Err(error("invalid constant count"));
        }
        for _ in 0..count {
            let len = n(r, path)?;
            if len > LITERAL_LIMIT {
                return Err(error("bytecode text limit exceeded"));
            }
            budget.charge(len + 32, &error(""))?;
            let mut b = vec![0; len];
            r.read_exact(&mut b).map_err(|_| error("truncated text"))?;
            if !valid_text(&b) {
                return Err(error("invalid bytecode text"));
            }
            p.constants
                .push(String::from_utf8(b).map_err(|_| error("invalid bytecode text"))?);
        }
        let count = n(r, path)?;
        if count == 0 || count > 64 {
            return Err(error("invalid module count"));
        }
        for _ in 0..count {
            let m = Module {
                path: n(r, path)?,
                entry: n(r, path)?,
            };
            if m.path >= p.constants.len() {
                return Err(error("invalid module path"));
            }
            p.modules.push(m);
        }
        let count = n(r, path)?;
        if count > 1024 {
            return Err(error("invalid function count"));
        }
        for _ in 0..count {
            let name = n(r, path)?;
            let arity = n(r, path)?;
            let entry = n(r, path)?;
            if name >= p.constants.len() || arity > 64 {
                return Err(error("invalid function record"));
            }
            let mut parameters = Vec::new();
            for _ in 0..arity {
                let x = n(r, path)?;
                if x >= p.constants.len() {
                    return Err(error("invalid parameter name"));
                }
                parameters.push(x);
            }
            p.functions.push(Function {
                name,
                parameters,
                entry,
            });
        }
        let count = n(r, path)?;
        if count == 0 || count > 65536 {
            return Err(error("invalid instruction count"));
        }
        for _ in 0..count {
            let raw = n(r, path)?;
            let operand = n(r, path)?;
            let line = n(r, path)? as u32;
            let column = n(r, path)? as u32;
            let module = n(r, path)?;
            if module >= p.modules.len() {
                return Err(error("invalid instruction module"));
            }
            let op = Op::from(raw as u32).ok_or_else(|| error("invalid instruction"))?;
            if line == 0 || column == 0 {
                return Err(error("invalid instruction"));
            }
            if matches!(
                op,
                Op::Int
                    | Op::Float
                    | Op::Text
                    | Op::Load
                    | Op::Let
                    | Op::Var
                    | Op::Set
                    | Op::Member
                    | Op::Export
            ) && operand >= p.constants.len()
            {
                return Err(error("invalid constant reference"));
            }
            if matches!(op, Op::Jump | Op::JumpFalse | Op::And | Op::Or) && operand >= count {
                return Err(error("invalid branch target"));
            }
            if op == Op::Function && operand >= p.functions.len() {
                return Err(error("invalid function reference"));
            }
            if op == Op::Import && operand >= p.modules.len() {
                return Err(error("invalid module reference"));
            }
            if (op == Op::List && operand > 256)
                || (op == Op::Map && (operand > 256 || operand % 2 != 0))
            {
                return Err(error("invalid list literal size"));
            }
            if op == Op::Call && operand > 64 {
                return Err(error("invalid argument count"));
            }
            p.code.push(Instruction {
                op,
                operand,
                line,
                column,
                module,
            });
        }
        if p.modules.iter().any(|m| m.entry >= count) {
            return Err(error("invalid module entry"));
        }
        if p.functions.iter().any(|f| f.entry >= count) {
            return Err(error("invalid function entry"));
        }
        let mut tail = [0];
        if p.code.last().map(|i| i.op) != Some(Op::Halt)
            || r.read(&mut tail)
                .map_err(|_| error("invalid bytecode boundary"))?
                != 0
        {
            return Err(error("invalid bytecode boundary"));
        }
        Ok(p)
    }
}
