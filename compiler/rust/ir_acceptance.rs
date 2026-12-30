//! ==========================================================================
//! KELORIN / Lowering execution acceptance
//!
//! File     : compiler/rust/ir_acceptance.rs
//! Purpose  : Execute Kelorin-authored IR through an independent test adapter.
//! Boundary : Test-only linking; production compilation remains unchanged.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::program::{Function, Instruction, Module, Op, Program};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture(PathBuf);

impl Fixture {
    fn create() -> Self {
        let path = std::env::temp_dir().join(format!(
            "kelorin-ir-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&path).unwrap();
        for (name, text) in [
            ("capacity.kn", include_str!("../selfhost/capacity.kn")),
            ("diagnostics.kn", include_str!("../selfhost/diagnostics.kn")),
            ("lexer.kn", include_str!("../selfhost/lexer.kn")),
            ("syntax.kn", include_str!("../selfhost/syntax.kn")),
            ("expressions.kn", include_str!("../selfhost/expressions.kn")),
            ("parser.kn", include_str!("../selfhost/parser.kn")),
            ("ir.kn", include_str!("../selfhost/ir.kn")),
            ("ir_schema.kn", include_str!("../selfhost/ir_schema.kn")),
            ("ir_verify.kn", include_str!("../selfhost/ir_verify.kn")),
            ("lowering.kn", include_str!("../selfhost/lowering.kn")),
            ("ir_text.kn", include_str!("../selfhost/ir_text.kn")),
        ] {
            std::fs::write(path.join(name), text).unwrap();
        }
        Self(path)
    }

    fn lower(&self, name: &str, source: &str) -> RetainedModule {
        let source_path = self.0.join(name);
        std::fs::write(&source_path, source).unwrap();
        let output = self.0.join("inspection.kir");
        if output.exists() {
            std::fs::remove_file(&output).unwrap();
        }
        let script = format!(
            "import \"lowering.kn\" as lowering; import \"ir_text.kn\" as format; fn main() {{ let report = lowering.build({}, {}); if (!report[\"ok\"]) print(report[\"diagnostics\"][0][\"code\"]); assert(report[\"ok\"]); let encoded = format.encode(report[\"module\"]); assert(result_is_ok(encoded)); assert(result_is_ok(file_write_text({}, result_value(encoded)))); }}",
            quoted(source), quoted(source_path.to_str().unwrap()), quoted(output.to_str().unwrap())
        );
        let driver = self.0.join("probe.kn");
        std::fs::write(&driver, script).unwrap();
        let program = crate::frontend::compile(&driver).unwrap();
        crate::runtime::run(&program).unwrap_or_else(|e| panic!("lowering {source:?}: {e}"));
        RetainedModule::parse(&std::fs::read_to_string(output).unwrap())
    }

    fn compare(&self, sources: &[(&str, &str)], expected: Option<&str>) {
        let modules: Vec<_> = sources
            .iter()
            .map(|(name, text)| self.lower(name, text))
            .collect();
        let native = crate::frontend::compile(&self.0.join(sources[0].0)).unwrap();
        let candidate = link(&modules);
        let mut encoded = Vec::new();
        candidate.save(&mut encoded).unwrap();
        let restored = Program::load(&mut encoded.as_slice(), "candidate.kbc").unwrap();
        let authored = crate::kelorin_compiler::compile(&self.0.join(sources[0].0)).unwrap();
        let mut rewritten = Vec::new();
        authored.program.save(&mut rewritten).unwrap();
        assert_eq!(authored.bytes, rewritten);
        let results = [
            crate::runtime::run(&native),
            crate::runtime::run(&candidate),
            crate::runtime::run(&restored),
            crate::runtime::run(&authored.program),
        ];
        for result in &results {
            match (result, expected) {
                (Ok(()), None) => {}
                (Err(error), Some(message)) => assert!(error.message.contains(message), "{error}"),
                (actual, wanted) => panic!("{sources:?}: {actual:?}, expected {wanted:?}"),
            }
        }
        if expected.is_some() {
            assert_eq!(
                results[0].as_ref().unwrap_err().message,
                results[3].as_ref().unwrap_err().message
            );
            assert_eq!(
                results[0].as_ref().unwrap_err().message,
                results[1].as_ref().unwrap_err().message
            );
            assert_eq!(
                results[1].as_ref().unwrap_err().message,
                results[2].as_ref().unwrap_err().message
            );
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn quoted(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    )
}

fn unhex(value: &str) -> String {
    assert_eq!(value.len() % 2, 0);
    let bytes: Vec<_> = (0..value.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&value[i..i + 2], 16).unwrap())
        .collect();
    String::from_utf8(bytes).unwrap()
}

struct RetainedInstruction {
    op: Op,
    text: Option<String>,
    number: usize,
    line: u32,
    column: u32,
}
struct RetainedBody {
    name: String,
    parameters: Vec<String>,
    code: Vec<RetainedInstruction>,
}
struct RetainedModule {
    path: String,
    imports: Vec<String>,
    bodies: Vec<RetainedBody>,
}

impl RetainedModule {
    fn parse(value: &str) -> Self {
        let mut lines = value.lines();
        assert_eq!(lines.next(), Some("KELORIN-IR 1"));
        let header: Vec<_> = lines.next().unwrap().split('\t').collect();
        assert_eq!(header.len(), 3);
        assert_eq!(header[0], "M");
        let mut module = Self {
            path: unhex(header[1]),
            imports: Vec::new(),
            bodies: Vec::new(),
        };
        let mut open = false;
        for line in lines {
            let row: Vec<_> = line.split('\t').collect();
            match row[0] {
                "I" => {
                    assert!(!open);
                    assert_eq!(row.len(), 2);
                    module.imports.push(unhex(row[1]));
                }
                "B" => {
                    assert!(!open);
                    assert_eq!(row.len(), 5 + row[4].parse::<usize>().unwrap());
                    module.bodies.push(RetainedBody {
                        name: unhex(row[2]),
                        parameters: row[5..].iter().map(|p| unhex(p)).collect(),
                        code: Vec::new(),
                    });
                    open = true;
                }
                "O" => {
                    assert!(open);
                    assert_eq!(row.len(), 10);
                    let text = if row[2] == "T" {
                        Some(unhex(row[3]))
                    } else {
                        assert_eq!(row[2], "N");
                        None
                    };
                    let number = if text.is_none() {
                        row[3].parse().unwrap()
                    } else {
                        0
                    };
                    module
                        .bodies
                        .last_mut()
                        .unwrap()
                        .code
                        .push(RetainedInstruction {
                            op: operation(row[1]),
                            text,
                            number,
                            line: row[4].parse().unwrap(),
                            column: row[5].parse().unwrap(),
                        });
                }
                "E" => {
                    assert!(open);
                    assert_eq!(row.len(), 1);
                    open = false;
                }
                _ => panic!("invalid inspection record: {line}"),
            }
        }
        assert!(!open);
        module
    }
}

fn operation(name: &str) -> Op {
    match name {
        "int" => Op::Int,
        "text" => Op::Text,
        "true" => Op::True,
        "false" => Op::False,
        "unit" => Op::Unit,
        "load" => Op::Load,
        "let" => Op::Let,
        "var" => Op::Var,
        "set" => Op::Set,
        "pop" => Op::Pop,
        "enter" => Op::Enter,
        "leave" => Op::Leave,
        "add" => Op::Add,
        "sub" => Op::Sub,
        "mul" => Op::Mul,
        "div" => Op::Div,
        "mod" => Op::Mod,
        "neg" => Op::Neg,
        "not" => Op::Not,
        "eq" => Op::Eq,
        "ne" => Op::Ne,
        "lt" => Op::Lt,
        "le" => Op::Le,
        "gt" => Op::Gt,
        "ge" => Op::Ge,
        "boolean" => Op::Boolean,
        "jump" => Op::Jump,
        "jump_false" => Op::JumpFalse,
        "and" => Op::And,
        "or" => Op::Or,
        "function" => Op::Function,
        "call" => Op::Call,
        "return" => Op::Return,
        "halt" => Op::Halt,
        "import" => Op::Import,
        "member" => Op::Member,
        "export" => Op::Export,
        "list" => Op::List,
        "index" => Op::Index,
        "map" => Op::Map,
        "float" => Op::Float,
        _ => panic!("unknown operation: {name}"),
    }
}

fn constant(program: &mut Program, text: &str) -> usize {
    if let Some(index) = program.constants.iter().position(|value| value == text) {
        return index;
    }
    let index = program.constants.len();
    program.constants.push(text.to_owned());
    index
}

// Relocation only: this adapter does not inspect syntax or implement lowering.
// Local targets, function references, and explicit module paths become VM indices.

fn link(modules: &[RetainedModule]) -> Program {
    // Match physical file identities on both sides of an import. Keep original
    // source paths in the program so this normalization affects linking only.

    let module_paths: Vec<_> = modules
        .iter()
        .map(|module| {
            std::fs::canonicalize(&module.path).unwrap_or_else(|error| {
                panic!("cannot resolve fixture module {}: {error}", module.path)
            })
        })
        .collect();
    let mut program = Program::default();
    let mut offsets = Vec::new();
    let mut functions = Vec::new();
    let mut next = 0;
    for module in modules {
        let path = constant(&mut program, &module.path);
        program.modules.push(Module { path, entry: next });
        let mut local_offsets = Vec::new();
        let mut local_functions = vec![0];
        for (body_id, body) in module.bodies.iter().enumerate() {
            local_offsets.push(next);
            if body_id > 0 {
                let name = constant(&mut program, &body.name);
                let parameters = body
                    .parameters
                    .iter()
                    .map(|p| constant(&mut program, p))
                    .collect();
                local_functions.push(program.functions.len());
                program.functions.push(Function {
                    name,
                    parameters,
                    entry: next,
                });
            }
            next += body.code.len();
        }
        offsets.push(local_offsets);
        functions.push(local_functions);
    }
    for (module_id, module) in modules.iter().enumerate() {
        for (body_id, body) in module.bodies.iter().enumerate() {
            for item in &body.code {
                let operand = if let Some(text) = &item.text {
                    constant(&mut program, text)
                } else if matches!(item.op, Op::Jump | Op::JumpFalse | Op::And | Op::Or) {
                    offsets[module_id][body_id] + item.number
                } else if item.op == Op::Function {
                    functions[module_id][item.number]
                } else if item.op == Op::Import {
                    let path = PathBuf::from(&module.path)
                        .parent()
                        .unwrap()
                        .join(&module.imports[item.number])
                        .canonicalize()
                        .unwrap_or_else(|error| {
                            panic!(
                                "cannot resolve fixture import from {}: {error}",
                                module.path
                            )
                        });
                    module_paths
                        .iter()
                        .position(|module_path| module_path == &path)
                        .unwrap_or_else(|| {
                            panic!("fixture import is not supplied: {}", path.display())
                        })
                } else {
                    item.number
                };
                program.code.push(Instruction {
                    op: item.op,
                    operand,
                    line: item.line,
                    column: item.column,
                    module: module_id,
                });
            }
        }
    }
    // Format 4 requires a trailing halt even when the final independent body is
    // a function. No branch or function entry points at this container sentinel.

    program.code.push(Instruction {
        op: Op::Halt,
        operand: 0,
        line: 1,
        column: 1,
        module: 0,
    });
    program
}

#[test]
fn lowered_ir_matches_runtime_and_saved_bytecode() {
    let fixture = Fixture::create();
    let cases = [
        "assert(1+2*3==7); assert(9/2==4); assert(9%2==1); assert(-3+4==1);",
        "assert(1!=2); assert(1<2); assert(2<=2); assert(3>2); assert(3>=3); assert(!false);",
        "assert(-9223372036854775808 < 0); assert(0007 == 7);",
        "assert(length(\"世界😀\")==3); assert(\"a\\n\\t\\\"\"==\"a\\n\\t\\\"\");",
        "let x; assert(type_of(x)==\"unit\"); var n=1; n=n+2; assert(n==3);",
        "let x=1; {let x=x+1; assert(x==2);} assert(x==1);",
        "if(true) let x=1; else let x=2; assert(x==1);",
        "var n=0; while(n<4){n=n+1;} assert(n==4);",
        "var n=0; for(var i=0;i<5;i=i+1){let k=i; if(k==1)continue; {let m=k; if(m==4)break;} n=n+k;} assert(n==5);",
        "var n=0; for(;;){n=n+1; while(true){let k=n; break;} if(n<3){let k=n; continue;} break;} assert(n==3);",
        "var on=true; var n=0; for(;on;on=n<3&&(true||false)){n=n+1;} assert(n==3);",
        "let made=[]; for(var i=0;i<3;i=i+1){let k=i; fn f(){return k+i;} list_append(made,f);} assert(made[0]()==3); assert(made[2]()==5);",
        "var n=0; fn side(){n=n+1;return true;} false&&side(); true||side(); assert(n==0);",
        "assert(true&&true); assert(false||true); false&&missing; true||missing;",
        "fn f(n){if(n==0)return 0; return f(n-1);} assert(f(3)==0);",
        "fn f(){return later;} let later=4; assert(f()==4);",
        "let x=1; {fn f(){return x;} assert(f()==1); let x=2; assert(f()==2);}",
        "fn outer(){var n=0;fn next(){n=n+1;return n;}return next;} let f=outer();assert(f()==1);assert(f()==2);",
        "fn f(x){{let x=2;assert(x==2);}return x;} assert(f(1)==1);",
        "fn f(){ {return 9;} } assert(f()==9);",
        "fn f(){return;} assert(type_of(f())==\"unit\"); fn g(){} assert(type_of(g())==\"unit\");",
        "var a=0;var b=0;a=b=7;assert(a==7);assert(b==7);",
        "let a=[1,2,3];list_set(a,1,9);assert(a[1]==9); assert(length(a)==3);",
        "let m=map();map_set(m,\"value\",7);assert(m[\"value\"]==7);",
        "let k=\"b\"; let m={\"a\":[1,{}],k:{\"c\":2},\"a\"+k:3}; assert(length(m)==3); assert(m[\"b\"][\"c\"]==2); assert(m[\"ab\"]==3);",
        "assert(1.5+2.25==3.75); assert(-0.5<0.0); assert(1e3==1000.0); assert(7.5%2.0==1.5);",
        "assert(to_text(0.1+0.2)==\"0.30000000000000004\"); assert(float_truncate(-2.9)==-2);",
        "assert(to_text(-7)+to_text(true)==\"-7true\"); assert(result_value(to_integer(\"-42\"))==-42);",
        "let r=result_ok(bytes_from_text(\"世界\"));assert(result_is_ok(r));assert(length(result_value(r))==6);",
        "fn add(a,b){return a+b;}let funcs=[add];assert(funcs[0](2,3)==5);",
        "var n=0;fn next(){n=n+1;return n;}fn pair(a,b){assert(a==1);assert(b==2);}pair(next(),next());",
        "fn main(){assert(3*3==9);}",
    ];
    for source in cases {
        fixture.compare(&[("target.kn", source)], None);
    }
}

#[test]
fn lowered_ir_preserves_runtime_failures() {
    let fixture = Fixture::create();
    for (source, error) in [
        ("missing;", "undefined name"),
        ("let x=x;", "undefined name"),
        ("let x=1;x=2;", "immutable binding"),
        ("let x=1;let x=2;", "name already defined"),
        ("fn f(x){let x=2;}f(1);", "name already defined"),
        ("fn f(){return later;}f();let later=1;", "undefined name"),
        ("1/0;", "division by zero"),
        ("9223372036854775807+1;", "integer overflow"),
        ("1.0/0.0;", "division by zero"),
        ("1e308*10.0;", "float overflow"),
        ("1+1.0;", "two integers or two floats"),
        ("if(1);", "boolean"),
        ("true&&1;", "boolean"),
        ("false||1;", "boolean"),
        ("1();", "callee is not a function"),
        ("fn f(x){}f();", "argument"),
        ("[1][2];", "index"),
        ("let x=map();x.value;", "member access requires a module"),
    ] {
        fixture.compare(&[("target.kn", source)], Some(error));
    }
}

#[test]
fn lowered_ir_preserves_module_isolation_and_exports() {
    let fixture = Fixture::create();
    fixture.compare(
        &[
            (
                "target.kn",
                "import \"dependency.kn\" as d; assert(d.add(3,4)==7); assert(d.value==6);",
            ),
            (
                "dependency.kn",
                "let hidden=1;export let value=6;export fn add(a,b){return a+b;}",
            ),
        ],
        None,
    );
    fixture.compare(&[
        ("target.kn", "import \"dependency.kn\" as a;import \"dependency.kn\" as b; assert(a.next()==1);assert(b.next()==2);"),
        ("dependency.kn", "var n=0; export fn next(){n=n+1;return n;}"),
    ], None);
    fixture.compare(
        &[
            ("target.kn", "import \"dependency.kn\" as d;d.hidden;"),
            ("dependency.kn", "let hidden=1;"),
        ],
        Some("module member is not exported"),
    );
}

#[test]
fn lowering_does_not_execute_source_or_resolve_imports() {
    let fixture = Fixture::create();
    let target = fixture.0.join("must-not-exist.txt");
    let source = format!(
        "file_write_text({}, \"changed\"); import \"absent.kn\" as absent;",
        quoted(target.to_str().unwrap())
    );
    let module = fixture.lower("inert.kn", &source);
    assert_eq!(module.imports, vec!["absent.kn"]);
    assert!(!target.exists());
    assert!(!fixture.0.join("absent.kn").exists());
}

// A temporary directory may have both a symbolic and a physical path. Exercise
// both directions without relying on the host's temporary-directory layout.

#[cfg(unix)]
#[test]
fn lowered_ir_links_modules_through_directory_aliases() {
    let fixture = Fixture::create();
    std::os::unix::fs::symlink(&fixture.0, fixture.0.join("alias")).unwrap();
    let source = "import \"dependency.kn\" as d; assert(d.value==7);";
    let dependency = "export let value=7;";

    fixture.compare(
        &[("target.kn", source), ("alias/dependency.kn", dependency)],
        None,
    );
    fixture.compare(
        &[("alias/target.kn", source), ("dependency.kn", dependency)],
        None,
    );
}
