//! ==========================================================================
//! KELORIN / Check
//!
//! File     : compiler/rust/check.rs
//! Purpose  : Report mistakes in names, members, and calls before running.
//! Contract : An error is reported only where evaluation would always fail.
//!            Anything that could work on some path stays silent. Warnings
//!            never reject a program.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{
    bindings::{Flow, Layout, Origin},
    frontend::{self, Documents, Statement},
    program::*,
    runtime::BUILTINS,
};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

/// Findings kept for one file. Errors are kept before warnings.
const FILE_LIMIT: usize = 100;
/// Longer names are never compared to suggest a correction.
const SUGGESTION_LIMIT: usize = 64;
/// The most changes a suggestion may be away from the name in the source.
const DISTANCE_LIMIT: usize = 3;
/// One column for each character of the longest compared name, and one more.
const ROW: usize = SUGGESTION_LIMIT + DISTANCE_LIMIT + 1;
/// How many bindings a value may pass through before it counts as unknown.
const TRACE_LIMIT: usize = 32;

/// Check a file and every module it imports.
pub(crate) fn check_file(path: &Path) -> Outcome<Vec<Diagnostic>> {
    let (program, outline) = frontend::compile_outlined(path)?;
    Ok(analyze(&program, &outline))
}

/// Check an open document. Findings in imported modules are left out, because
/// they belong to the documents of those modules.
pub(crate) fn check_document(path: &Path, documents: Documents) -> Outcome<Vec<Diagnostic>> {
    let (program, outline) = frontend::compile_document(path, documents)?;
    let mut findings = analyze(&program, &outline);
    findings.retain(|item| item.path == program.constants[program.modules[0].path]);
    Ok(findings)
}

/// Report all findings by module, then by position.
pub(crate) fn analyze(program: &Program, outline: &[Statement]) -> Vec<Diagnostic> {
    let Some(layout) = Layout::build(program, outline) else {
        return Vec::new();
    };
    let checker = Checker {
        flow: Flow::follow(&layout),
        producers: producers(program),
        exports: exports(&layout),
        layout,
        values: HashMap::new(),
        findings: Vec::new(),
    };
    checker.finish(outline)
}

/// Where to look for a name similar to one that does not exist.
enum Hint {
    None,
    Scope(usize, usize),
    Exports(usize, usize),
}

struct Finding {
    severity: Severity,
    code: &'static str,
    module: usize,
    start: (u32, u32),
    end: (u32, u32),
    message: String,
    hint: Hint,
}

/// A value whose identity cannot change between runs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Known {
    Builtin(usize),
    Function(usize),
    Module(usize),
}

struct Checker<'a> {
    layout: Layout<'a>,
    flow: Flow,
    // For each instruction, the one that made its first operand.
    producers: Vec<Option<usize>>,
    exports: Vec<HashSet<usize>>,
    values: HashMap<usize, Option<Vec<Known>>>,
    findings: Vec<Finding>,
}

impl Checker<'_> {
    fn finish(mut self, outline: &[Statement]) -> Vec<Diagnostic> {
        for pc in 0..self.layout.program.code.len() {
            match self.layout.program.code[pc].op {
                Op::Load | Op::Set => self.check_name(pc),
                Op::Member => self.check_member(pc),
                Op::Call => self.check_call(pc),
                _ => {}
            }
        }
        self.check_duplicates();
        self.check_unused();
        self.check_unreachable(outline);
        self.report()
    }

    fn check_name(&mut self, pc: usize) {
        let Some(targets) = self.flow.targets.get(&pc) else {
            return;
        };
        let i = self.layout.program.code[pc];
        let name = self.layout.names[i.operand];
        if targets.bindings.is_empty() {
            self.undefined(pc, name);
        } else if i.op == Op::Set && !targets.assignable {
            let text = self.layout.text(name);
            let declared = self.describe(targets.bindings[0]);
            let message = format!("cannot assign to immutable binding '{text}' ({declared})");
            self.name_error(pc, "immutable_write", message, Hint::None);
        }
    }

    fn undefined(&mut self, pc: usize, name: usize) {
        let Some(scope) = self.layout.scopes.active(pc) else {
            return;
        };
        let text = self.layout.text(name);
        // A declaration that exists but has never run by now needs moving, not
        // renaming.
        let late = self.layout.visible(scope, name);
        let line = late.iter().find_map(|id| self.line(*id));
        let (message, hint) = match line {
            Some(line) => (
                format!("undefined name '{text}': its declaration on line {line} has not run"),
                Hint::None,
            ),
            None => (format!("undefined name '{text}'"), Hint::Scope(scope, name)),
        };
        self.name_error(pc, "unresolved_name", message, hint);
    }

    fn check_member(&mut self, pc: usize) {
        let name = self.layout.names[self.layout.program.code[pc].operand];
        let Some(modules) = self.operand_modules(pc) else {
            return;
        };
        if modules.iter().any(|id| self.exports[*id].contains(&name)) {
            return;
        }
        let module = modules[0];
        let text = self.layout.text(name);
        let file = self.file_name(module);
        let private = self
            .layout
            .members(module, name)
            .iter()
            .any(|id| self.layout.list[*id].pc.is_some());
        let (message, hint) = if private {
            (format!("'{text}' is not exported by '{file}'"), Hint::None)
        } else {
            (
                format!("'{file}' has no exported member '{text}'"),
                Hint::Exports(module, name),
            )
        };
        self.name_error(pc, "missing_export", message, hint);
    }

    // The modules a member access may read from, if it can only be modules.
    fn operand_modules(&mut self, pc: usize) -> Option<Vec<usize>> {
        let object = self.producers[pc]?;
        self.value(object, 0)?
            .into_iter()
            .map(|value| match value {
                Known::Module(id) => Some(id),
                _ => None,
            })
            .collect()
    }

    fn check_call(&mut self, pc: usize) {
        let call = self.layout.program.code[pc];
        let Some(callee) = self.producers[pc] else {
            return;
        };
        let Some(targets) = self.value(callee, 0) else {
            return;
        };
        let arities: Option<Vec<usize>> = targets.iter().map(|value| self.arity(*value)).collect();
        let Some(arities) = arities else {
            return;
        };
        if arities.contains(&call.operand) {
            return;
        }
        let (name, end) = self.name_at(callee);
        let expected = if arities.iter().all(|count| *count == arities[0]) {
            let plural = if arities[0] == 1 { "" } else { "s" };
            format!("'{name}' expects {} argument{plural}", arities[0])
        } else {
            format!("no declaration of '{name}' accepts this call")
        };
        self.findings.push(Finding {
            severity: Severity::Error,
            code: "arity",
            module: call.module,
            start: (call.line, call.column),
            end,
            message: format!("{expected}, got {}", call.operand),
            hint: Hint::None,
        });
    }

    fn arity(&self, value: Known) -> Option<usize> {
        match value {
            Known::Builtin(id) => Some(BUILTINS[id].1),
            Known::Function(id) => Some(self.layout.program.functions[id].parameters.len()),
            Known::Module(_) => None,
        }
    }

    // Everything the instruction can produce, or nothing when any of it is not
    // known. A cycle meets its own unfinished entry and stays unknown.

    fn value(&mut self, pc: usize, depth: usize) -> Option<Vec<Known>> {
        if let Some(value) = self.values.get(&pc) {
            return value.clone();
        }
        self.values.insert(pc, None);
        let value = if depth < TRACE_LIMIT {
            self.trace(pc, depth + 1)
        } else {
            None
        };
        self.values.insert(pc, value.clone());
        value
    }

    fn trace(&mut self, pc: usize, depth: usize) -> Option<Vec<Known>> {
        let i = self.layout.program.code[pc];
        let bindings = match i.op {
            Op::Import => return Some(vec![Known::Module(i.operand)]),
            Op::Load => {
                let targets = self.flow.targets.get(&pc)?;
                targets.complete.then(|| targets.bindings.clone())?
            }
            Op::Member => self.exported_bindings(pc, depth)?,
            _ => return None,
        };
        let mut found = Vec::new();
        for id in bindings {
            for value in self.bound(id, depth)? {
                if !found.contains(&value) {
                    found.push(value);
                }
            }
        }
        (!found.is_empty()).then_some(found)
    }

    fn exported_bindings(&mut self, pc: usize, depth: usize) -> Option<Vec<usize>> {
        let name = self.layout.names[self.layout.program.code[pc].operand];
        let object = self.producers[pc]?;
        let mut bindings = Vec::new();
        for value in self.value(object, depth)? {
            let Known::Module(module) = value else {
                return None;
            };
            if self.exports[module].contains(&name) {
                bindings.extend(self.flow.final_members(&self.layout, module, name)?);
            }
        }
        Some(bindings)
    }

    fn bound(&mut self, id: usize, depth: usize) -> Option<Vec<Known>> {
        let binding = &self.layout.list[id];
        match binding.origin {
            Origin::Builtin(id) => Some(vec![Known::Builtin(id)]),
            Origin::Function(id) => Some(vec![Known::Function(id)]),
            Origin::Let => {
                let initializer = self.producers[binding.pc?]?;
                self.value(initializer, depth)
            }
            Origin::Parameter | Origin::Var => None,
        }
    }

    fn check_duplicates(&mut self) {
        for (id, earlier) in std::mem::take(&mut self.flow.duplicates) {
            let Some(pc) = self.layout.list[id].pc else {
                continue;
            };
            let text = self.layout.text(self.layout.list[id].name);
            let declared = self.describe(earlier);
            let message = format!("'{text}' is already defined in this scope ({declared})");
            self.name_error(pc, "duplicate_binding", message, Hint::None);
        }
    }

    fn check_unused(&mut self) {
        for id in 0..self.layout.list.len() {
            let binding = &self.layout.list[id];
            let Some(pc) = binding.pc.filter(|pc| self.flow.reached[*pc]) else {
                continue;
            };
            let text = self.layout.text(binding.name);
            if self.flow.read[id] || text.starts_with('_') {
                continue;
            }
            let imported = self.producers[pc]
                .is_some_and(|source| self.layout.program.code[source].op == Op::Import);
            let (code, message) = if imported {
                ("unused_import", format!("import '{text}' is never used"))
            } else if self.layout.is_module(binding.scope) {
                continue;
            } else if self.flow.written[id] {
                (
                    "unused_binding",
                    format!("'{text}' is assigned but never read"),
                )
            } else {
                ("unused_binding", format!("'{text}' is never used"))
            };
            self.name_finding(pc, Severity::Warning, code, message, Hint::None);
        }
    }

    // One warning covers the rest of a block, from its first statement that
    // cannot run to its last.

    fn check_unreachable(&mut self, outline: &[Statement]) {
        let mut regions: HashMap<usize, usize> = HashMap::new();
        for (id, statement) in outline.iter().enumerate() {
            let Some(previous) = statement.previous else {
                continue;
            };
            if self.flow.reached[statement.pc] {
                continue;
            }
            if let Some(region) = regions.get(&previous).copied() {
                self.findings[region].end = statement.end;
                regions.insert(id, region);
            } else if self.flow.reached[outline[previous].pc] {
                regions.insert(id, self.findings.len());
                self.findings.push(Finding {
                    severity: Severity::Warning,
                    code: "unreachable_code",
                    module: self.layout.program.code[statement.pc].module,
                    start: statement.start,
                    end: statement.end,
                    message: "unreachable code".into(),
                    hint: Hint::None,
                });
            }
        }
    }

    fn line(&self, id: usize) -> Option<u32> {
        let pc = self.layout.list[id].pc?;
        Some(self.layout.program.code[pc].line)
    }

    fn describe(&self, id: usize) -> String {
        match (self.layout.list[id].origin, self.line(id)) {
            (Origin::Builtin(_), _) => "built-in function".into(),
            (Origin::Parameter, _) => "parameter".into(),
            (_, Some(line)) => format!("declared on line {line}"),
            _ => "declared earlier".into(),
        }
    }

    fn file_name(&self, module: usize) -> &str {
        let program = self.layout.program;
        let path = &program.constants[program.modules[module].path];
        Path::new(path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(path)
    }

    // The name an instruction works on, and where its text ends.
    fn name_at(&self, pc: usize) -> (&str, (u32, u32)) {
        let program = self.layout.program;
        let i = program.code[pc];
        let name = match i.op {
            Op::Function => program.functions[i.operand].name,
            _ => i.operand,
        };
        let text = &program.constants[name];
        (text, (i.line, i.column + text.len() as u32))
    }

    fn name_error(&mut self, pc: usize, code: &'static str, message: String, hint: Hint) {
        self.name_finding(pc, Severity::Error, code, message, hint);
    }

    fn name_finding(
        &mut self,
        pc: usize,
        severity: Severity,
        code: &'static str,
        message: String,
        hint: Hint,
    ) {
        let i = self.layout.program.code[pc];
        let (_, end) = self.name_at(pc);
        self.findings.push(Finding {
            severity,
            code,
            module: i.module,
            start: (i.line, i.column),
            end,
            message,
            hint,
        });
    }

    fn report(mut self) -> Vec<Diagnostic> {
        let mut findings = std::mem::take(&mut self.findings);
        findings.sort_by_key(|item| (item.module, item.severity, item.start));
        let mut reports = Vec::new();
        let mut rest = findings.as_slice();
        while let Some(first) = rest.first() {
            let same = |item: &&Finding| item.module == first.module;
            let (file, others) = rest.split_at(rest.iter().take_while(same).count());
            self.report_file(file, &mut reports);
            rest = others;
        }
        reports
    }

    fn report_file(&self, findings: &[Finding], reports: &mut Vec<Diagnostic>) {
        let mut kept: Vec<_> = findings.iter().take(FILE_LIMIT).collect();
        kept.sort_by_key(|item| (item.start, item.severity));
        reports.extend(kept.iter().map(|item| self.diagnostic(item)));
        if let (Some(last), true) = (kept.last(), findings.len() > FILE_LIMIT) {
            reports.push(self.omitted(last, findings.len() - FILE_LIMIT));
        }
    }

    fn diagnostic(&self, item: &Finding) -> Diagnostic {
        let mut message = item.message.clone();
        if let Some(name) = self.suggestion(&item.hint) {
            message.push_str(&format!("; did you mean '{name}'?"));
        }
        let program = self.layout.program;
        let path = &program.constants[program.modules[item.module].path];
        Diagnostic::new(path, item.start.0, item.start.1, message)
            .with_code(item.code)
            .with_severity(item.severity)
            .with_span(item.end.0, item.end.1)
    }

    fn omitted(&self, last: &Finding, count: usize) -> Diagnostic {
        self.diagnostic(&Finding {
            severity: Severity::Warning,
            code: "finding_limit",
            message: format!("{count} more findings in this file are not shown"),
            hint: Hint::None,
            ..*last
        })
    }

    fn suggestion(&self, hint: &Hint) -> Option<&str> {
        match hint {
            Hint::None => None,
            Hint::Scope(scope, name) => {
                let names = self
                    .layout
                    .around(*scope)
                    .flat_map(|scope| self.layout.declared_in(scope))
                    .map(|name| self.layout.text(name));
                closest(self.layout.text(*name), names)
            }
            Hint::Exports(module, name) => {
                let names = self.exports[*module]
                    .iter()
                    .map(|name| self.layout.text(*name));
                closest(self.layout.text(*name), names)
            }
        }
    }
}

// Expressions leave exactly one value, and statements leave none, so reading
// the instructions in order is enough to pair each operand with its source.

fn producers(program: &Program) -> Vec<Option<usize>> {
    let mut stack: Vec<usize> = Vec::new();
    let mut producers = Vec::with_capacity(program.code.len());
    for (pc, i) in program.code.iter().enumerate() {
        let (taken, made) = operands(i);
        let first = stack.len().saturating_sub(taken);
        producers.push(stack.get(first).copied().filter(|_| taken > 0));
        stack.truncate(first);
        if made {
            stack.push(pc);
        }
    }
    producers
}

// How many values an instruction takes, and whether it leaves one.
fn operands(i: &Instruction) -> (usize, bool) {
    match i.op {
        Op::Int | Op::Float | Op::Text | Op::True | Op::False | Op::Unit => (0, true),
        Op::Load | Op::Import => (0, true),
        Op::Set | Op::Neg | Op::Not | Op::Boolean | Op::Member => (1, true),
        Op::Let | Op::Var | Op::Pop | Op::JumpFalse | Op::And | Op::Or | Op::Return => (1, false),
        Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Mod | Op::Index => (2, true),
        Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge => (2, true),
        Op::Call => (i.operand + 1, true),
        Op::List | Op::Map => (i.operand, true),
        Op::Enter | Op::Leave | Op::Jump | Op::Function | Op::Halt | Op::Export => (0, false),
    }
}

fn exports(layout: &Layout<'_>) -> Vec<HashSet<usize>> {
    let mut exports = vec![HashSet::new(); layout.program.modules.len()];
    for i in &layout.program.code {
        if i.op == Op::Export {
            exports[i.module].insert(layout.names[i.operand]);
        }
    }
    exports
}

// The nearest name within a distance that grows with its length. Equal
// distances are decided alphabetically, which keeps output deterministic.

fn closest<'n>(wanted: &str, names: impl Iterator<Item = &'n str>) -> Option<&'n str> {
    if wanted.len() > SUGGESTION_LIMIT {
        return None;
    }
    let limit = match wanted.len() {
        0..=2 => 0,
        3..=5 => 1,
        6..=8 => 2,
        _ => DISTANCE_LIMIT,
    };
    let folded = wanted.to_ascii_lowercase();
    names
        .filter(|name| name.len().abs_diff(wanted.len()) <= limit)
        .map(|name| (distance(&folded, &name.to_ascii_lowercase()), name))
        .filter(|(distance, _)| *distance <= limit)
        .min()
        .map(|(_, name)| name)
}

// Count inserted, removed, replaced, and swapped neighbouring characters. The
// caller bounds both lengths, so three fixed rows are enough and no memory is
// allocated for each compared name.
fn distance(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut before = [0; ROW];
    let mut above: [usize; ROW] = std::array::from_fn(|column| column);
    for i in 1..=a.len() {
        let mut row = [i; ROW];
        for j in 1..=b.len() {
            let replaced = above[j - 1] + usize::from(a[i - 1] != b[j - 1]);
            let mut best = replaced.min(above[j] + 1).min(row[j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(before[j - 2] + 1);
            }
            row[j] = best;
        }
        before = std::mem::replace(&mut above, row);
    }
    above[b.len()]
}
