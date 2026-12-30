//! ==========================================================================
//! KELORIN / Check acceptance
//!
//! File     : compiler/rust/check_acceptance.rs
//! Purpose  : Compare every finding with what random programs really do.
//! Contract : An error must fail exactly where it was reported whenever that
//!            place is reached. A warning must describe code without effect.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{
    check,
    frontend::{self, Documents, Statement},
    program::*,
    runtime,
};
use std::{fs, path::PathBuf};

const VALUES: [&str; 5] = ["a", "b", "c", "length", "_d"];
const FUNCTIONS: [(&str, usize); 4] = [("f", 0), ("g", 1), ("h", 2), ("type_of", 1)];
const MODULES: [&str; 2] = ["m", "n"];
const PROBE: &str = "invalid integer constant";

/// A small deterministic generator keeps every failure reproducible.
struct Source {
    state: u64,
    depth: usize,
    loops: usize,
    functions: usize,
    counter: usize,
    // How often a risky choice is replaced by one that works, in percent.
    care: usize,
    // Aliases of imported modules that this file may use.
    aliases: Vec<&'static str>,
}

impl Source {
    fn new(seed: u64, care: usize) -> Self {
        Self {
            state: seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
            care,
            depth: 0,
            loops: 0,
            functions: 0,
            counter: 0,
            aliases: Vec::new(),
        }
    }

    fn below(&mut self, limit: usize) -> usize {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        (self.state >> 33) as usize % limit
    }

    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }

    fn careful(&mut self) -> bool {
        self.chance(self.care)
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }

    fn alias(&mut self) -> &'static str {
        if self.aliases.is_empty() || !self.careful() && self.chance(5) {
            return self.pick(&MODULES);
        }
        let aliases = self.aliases.clone();
        self.pick(&aliases)
    }

    fn arguments(&mut self, arity: usize) -> String {
        let mistaken = !self.careful() && self.chance(6);
        let count = if mistaken { self.below(4) } else { arity };
        let items: Vec<_> = (0..count).map(|_| self.value()).collect();
        items.join(", ")
    }

    fn value(&mut self) -> String {
        self.depth += 1;
        let text = match self.below(if self.depth > 4 { 5 } else { 12 }) {
            0 | 1 => self.below(9).to_string(),
            2 | 3 => self.name().into(),
            4 => self.pick(&FUNCTIONS).0.into(),
            5 => format!("[{}, {}]", self.value(), self.value()),
            6 => format!("({} = {})", self.target(), self.value()),
            7 => format!("({} && {})", self.condition(), self.condition()),
            8..=10 if self.aliases.is_empty() && self.careful() => self.name().into(),
            8 => format!("{}.{}", self.alias(), self.pick(&["a", "b", "g", "inner"])),
            9 => {
                let (name, arity) = self.pick(&FUNCTIONS);
                format!("{}.{name}({})", self.alias(), self.arguments(arity))
            }
            10 => format!("{}.inner.f({})", self.alias(), self.arguments(0)),
            _ => {
                let (name, arity) = self.pick(&FUNCTIONS);
                format!("{name}({})", self.arguments(arity))
            }
        };
        self.depth -= 1;
        text
    }

    fn condition(&mut self) -> &'static str {
        self.pick(&["true", "false"])
    }

    fn name(&mut self) -> &'static str {
        if self.careful() {
            self.pick(&VALUES[..4])
        } else {
            self.pick(&VALUES)
        }
    }

    // Careful programs never hide the mutable `c` behind another binding.
    fn target(&mut self) -> &'static str {
        if self.careful() {
            "c"
        } else {
            self.pick(&VALUES)
        }
    }

    fn declaration(&mut self) -> String {
        if self.careful() {
            let word = self.pick(&["let", "var"]);
            let name = self.pick(&["a", "b", "_d"]);
            let value = self.value();
            return format!("{{ {word} {name} = {value}; {} }}", self.statement());
        }
        if self.chance(35) {
            let (name, arity) = self.pick(&FUNCTIONS[..3]);
            if self.chance(25) {
                let (other, _) = self.pick(&FUNCTIONS);
                let word = self.pick(&["let", "var"]);
                return format!("{word} {name} = {other};");
            }
            return self.function(name, arity);
        }
        let word = self.pick(&["let", "var", "var"]);
        let name = self.pick(&VALUES);
        format!("{word} {name} = {};", self.value())
    }

    fn function(&mut self, name: &str, arity: usize) -> String {
        let parameters = ["a", "p"][..arity].join(", ");
        let loops = std::mem::take(&mut self.loops);
        self.functions += 1;
        let body = self.block();
        self.functions -= 1;
        self.loops = loops;
        format!("fn {name}({parameters}) {body}")
    }

    fn block(&mut self) -> String {
        self.depth += 1;
        let count = self.below(if self.depth > 4 { 2 } else { 5 });
        let items: Vec<_> = (0..count).map(|_| self.statement()).collect();
        self.depth -= 1;
        format!("{{ {} }}", items.join("\n"))
    }

    fn statement(&mut self) -> String {
        if self.depth > 5 {
            return format!("{};", self.value());
        }
        match self.below(18) {
            16 | 17 => self.tricky(),
            0..=4 => self.declaration(),
            // Functions held in mutable bindings must never count as known.
            5 if !self.careful() => {
                let (name, _) = self.pick(&FUNCTIONS);
                format!("{name} = {};", self.pick(&FUNCTIONS).0)
            }
            5 | 6 => format!("{} = {};", self.target(), self.value()),
            7 => format!("if ({}) {}", self.condition(), self.body()),
            8 => format!(
                "if ({}) {} else {}",
                self.condition(),
                self.body(),
                self.body()
            ),
            9 => self.block(),
            10 | 11 => self.repeat(),
            12 if self.loops > 0 => self.pick(&["break;", "continue;"]).into(),
            12 | 13 if self.functions > 0 => format!("return {};", self.value()),
            14 => ";".into(),
            _ => format!("{};", self.value()),
        }
    }

    // Short programs in which the outcome depends on what has already run.
    // Free choices alone would produce these combinations too rarely.
    fn tricky(&mut self) -> String {
        let name = self.pick(&["a", "b", "c"]);
        let word = self.pick(&["let", "var"]);
        let other = self.pick(&["let", "var"]);
        let when = self.condition();
        let (first, _) = self.pick(&FUNCTIONS);
        let (second, arity) = self.pick(&FUNCTIONS);
        let arguments = self.arguments(arity);
        match self.below(9) {
            0 => format!("{{ if ({when}) {word} {name} = 1; {other} {name} = 2; }}"),
            1 => format!("{{ if ({when}) {word} {name} = 1; {name} = 2; }}"),
            2 => format!("{{ fn k() {{ return {name}; }} k(); {word} {name} = 1; k(); }}"),
            3 => format!("{{ fn k() {{ {name} = 3; }} if ({when}) {word} {name} = 1; k(); }}"),
            4 => format!("{{ {word} k = {first}; k = {second}; k({arguments}); }}"),
            5 => format!("{{ var k = {first}; if ({when}) k = {second}; k({arguments}); }}"),
            6 => format!("{{ fn k(q) {{ return q({arguments}); }} k({first}); k({second}); }}"),
            7 => format!(
                "for (var j = 0; j < 2; j = j + 1) {{ if (j == 1) {word} {name} = 1; {name}; }}"
            ),
            // More declarations than the analysis keeps for one name.
            _ => {
                let many = format!("if (false) let k = {first};").repeat(9);
                format!("{{ {many} fn r() {{ k({arguments}); }} let k = {second}; r(); }}")
            }
        }
    }

    // Declarations without braces belong to the scope around the statement.
    fn body(&mut self) -> String {
        if self.chance(40) {
            self.statement()
        } else {
            self.block()
        }
    }

    fn repeat(&mut self) -> String {
        self.counter += 1;
        let i = format!("i{}", self.counter);
        self.loops += 1;
        let body = self.body();
        self.loops -= 1;
        if self.chance(20) {
            return format!("while ({}) {{ {body} break; }}", self.condition());
        }
        format!("for (var {i} = 0; {i} < 2; {i} = {i} + 1) {body}")
    }

    fn export(&mut self, percent: usize) -> &'static str {
        if self.careful() || self.chance(percent) {
            "export "
        } else {
            ""
        }
    }

    fn module(&mut self, imports: &[&'static str], entry: bool) -> String {
        let mut items = Vec::new();
        for name in imports {
            if self.careful() || self.chance(85) {
                items.push(format!("import \"{name}.kn\" as {name};"));
                self.aliases.push(name);
            }
        }
        // Common names make it likely that execution gets far.
        for (name, chance) in [("a", 80), ("b", 70), ("c", 50)] {
            if self.careful() || self.chance(chance) {
                let export = self.export(50);
                items.push(format!("{export}var {name} = {};", self.below(9)));
            }
        }
        if !entry && (self.careful() || self.chance(60)) {
            let inner = if self.careful() && !imports.is_empty() {
                "n"
            } else {
                self.pick(&["n", "a", "b"])
            };
            items.push(format!("export let inner = {inner};"));
        }
        for (name, arity) in &FUNCTIONS[..3] {
            if self.careful() || self.chance(70) {
                let export = self.export(60);
                let at = self.below(items.len() + 1).max(imports.len());
                let function = format!("{export}{}", self.function(name, *arity));
                items.insert(at.min(items.len()), function);
            }
        }
        for _ in 0..self.below(4) {
            items.push(self.statement());
        }
        if entry {
            self.functions += 1;
            let body: Vec<_> = (0..6).map(|_| self.statement()).collect();
            items.push(format!("fn main() {{ {} }}", body.join("\n")));
        }
        items.join("\n")
    }
}

struct Folder(PathBuf);

impl Folder {
    // Imports resolve on disk; the text of each module comes from memory.
    fn create() -> Self {
        let name = format!("kelorin-check-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        fs::create_dir_all(&folder).unwrap();
        for name in ["main", "m", "n"] {
            fs::write(folder.join(format!("{name}.kn")), "").unwrap();
        }
        Self(fs::canonicalize(folder).unwrap())
    }

    fn compile(&self, seed: u64) -> (Program, Vec<Statement>, String) {
        let care = [0, 60, 90, 97][seed as usize % 4];
        let main = Source::new(seed, care).module(&["m", "n"], true);
        let documents = Documents::from([
            (self.0.join("main.kn"), main.clone()),
            (
                self.0.join("m.kn"),
                Source::new(seed ^ 0x5555, care).module(&["n"], false),
            ),
            (
                self.0.join("n.kn"),
                Source::new(seed ^ 0xaaaa, care).module(&[], false),
            ),
        ]);
        let text = format!("{documents:#?}");
        let (program, outline) =
            frontend::compile_document(&self.0.join("main.kn"), documents).unwrap();
        (program, outline, text)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Where and why a program stopped, or nothing when it finished.
type Stop = Option<(String, u32, u32, String)>;

fn run(program: &Program) -> Stop {
    let mut machine = runtime::machine(program);
    machine.step_limit = 20_000;
    machine.call_limit = 24;
    runtime::entry_function(&mut machine, "main")
        .and_then(|main| machine.call(main, &[]))
        .err()
        .map(|error| (error.path, error.line, error.column, error.message))
}

fn copy(program: &Program) -> Program {
    let mut bytes = Vec::new();
    program.save(&mut bytes).unwrap();
    Program::load(&mut bytes.as_slice(), "copy").unwrap()
}

// Replace instructions with one that always stops with its own message.
fn reaches(program: &Program, places: &[usize]) -> bool {
    let mut probe = copy(program);
    for pc in places {
        probe.code[*pc].op = Op::Int;
        probe.code[*pc].operand = 0;
    }
    run(&probe).is_some_and(|(_, _, _, message)| message == PROBE)
}

fn located(program: &Program, item: &Diagnostic, operations: &[Op]) -> Vec<usize> {
    let start = (item.line, item.column);
    let end = (item.end_line, item.end_column);
    (0..program.code.len())
        .filter(|pc| {
            let i = &program.code[*pc];
            let inside = (i.line, i.column) >= start && (i.line, i.column) < end;
            let exact = (i.line, i.column) == start && operations.contains(&i.op);
            program.constants[program.modules[i.module].path] == item.path
                && (exact || operations.is_empty() && inside)
        })
        .collect()
}

#[derive(Default, Debug)]
struct Totals {
    programs: usize,
    finished: usize,
    errors: usize,
    confirmed: usize,
    warnings: usize,
    // Failures that checking could have described but did not claim.
    silent: usize,
}

const DECLARATIONS: [Op; 3] = [Op::Let, Op::Var, Op::Function];

fn expectation(code: &str) -> (&'static [Op], &'static [&'static str]) {
    match code {
        "unresolved_name" => (&[Op::Load, Op::Set], &["undefined name"]),
        // The binding is immutable if it exists by then.
        "immutable_write" => (&[Op::Set], &["immutable binding", "undefined name"]),
        "missing_export" => (&[Op::Member], &["not exported or does not exist"]),
        "arity" => (&[Op::Call], &["argument"]),
        "duplicate_binding" => (&DECLARATIONS, &["already defined"]),
        other => panic!("unexpected error code {other}"),
    }
}

fn confirm_error(program: &Program, item: &Diagnostic, stop: &Stop) -> bool {
    let (operations, messages) = expectation(item.code.as_deref().unwrap());
    let places = located(program, item, operations);
    assert_eq!(places.len(), 1, "ambiguous place: {item}");
    if !reaches(program, &places) {
        return false;
    }
    let Some((path, line, column, message)) = stop else {
        panic!("false error: {item}");
    };
    assert!(
        (path, *line, *column) == (&item.path, item.line, item.column)
            && messages.iter().any(|part| message.contains(part)),
        "false error: {item}\nstopped at {path}:{line}:{column}: {message}"
    );
    true
}

fn confirm_warning(program: &Program, item: &Diagnostic, stop: &Stop) {
    if item.code.as_deref() == Some("unreachable_code") {
        assert!(!reaches(program, &located(program, item, &[])), "{item}");
        return;
    }
    let conflict = stop
        .as_ref()
        .is_some_and(|(_, _, _, message)| message.contains("already defined"));
    if conflict || !item.message.ends_with("never used") {
        return;
    }
    // Nothing may notice when an unused declaration gets a different name.
    let mut renamed = copy(program);
    let pc = located(program, item, &DECLARATIONS)[0];
    match renamed.code[pc].op {
        Op::Function => {
            let function = renamed.code[pc].operand;
            renamed.functions[function].name = 0;
        }
        _ => renamed.code[pc].operand = 0,
    }
    assert_eq!(&run(&renamed), stop, "{item}");
}

fn verify(program: &Program, outline: &[Statement], totals: &mut Totals) {
    let findings = check::analyze(program, outline);
    let stop = run(program);
    totals.programs += 1;
    totals.finished += usize::from(stop.is_none());
    let mut explained = false;
    for item in &findings {
        if item.is_error() {
            totals.errors += 1;
            let confirmed = confirm_error(program, item, &stop);
            totals.confirmed += usize::from(confirmed);
            explained |= confirmed;
        } else if item.code.as_deref() != Some("finding_limit") {
            totals.warnings += 1;
            confirm_warning(program, item, &stop);
        }
    }
    let nameable = ["undefined name", "immutable", "already defined", "exported"];
    let claimed = |message: &str| nameable.iter().any(|part| message.contains(part));
    if !explained && stop.is_some_and(|(_, _, _, message)| claimed(&message)) {
        totals.silent += 1;
    }
}

#[test]
fn findings_match_what_random_programs_do() {
    let count = std::env::var("KELORIN_CHECK_PROGRAMS")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(1500);
    let folder = Folder::create();
    let mut totals = Totals::default();
    for seed in 1..=count {
        let (program, outline, text) = folder.compile(seed);
        let checked = std::panic::AssertUnwindSafe(|| verify(&program, &outline, &mut totals));
        if let Err(cause) = std::panic::catch_unwind(checked) {
            eprintln!("seed {seed}\n{}", text.replace("\\n", "\n"));
            std::panic::resume_unwind(cause);
        }
    }
    println!("{totals:?}");
    // The comparison means nothing unless many programs reach their mistakes.
    assert!(totals.confirmed * 10 > totals.programs, "{totals:?}");
    assert!(totals.finished * 50 > totals.programs, "{totals:?}");
}
