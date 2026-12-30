//! ==========================================================================
//! KELORIN / Independent syntax acceptance
//! File     : compiler/rust/syntax_acceptance.rs
//! Purpose  : Compare Kelorin-authored syntax acceptance with the bootstrap.
//! Boundary : This test adapter does not implement or replace the .kn parser.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture(PathBuf);
impl Fixture {
    fn create() -> Self {
        let directory = std::env::temp_dir().join(format!(
            "kelorin-syntax-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&directory).unwrap();
        for (name, source) in [
            ("capacity.kn", include_str!("../selfhost/capacity.kn")),
            ("diagnostics.kn", include_str!("../selfhost/diagnostics.kn")),
            ("lexer.kn", include_str!("../selfhost/lexer.kn")),
            ("syntax.kn", include_str!("../selfhost/syntax.kn")),
            ("expressions.kn", include_str!("../selfhost/expressions.kn")),
            ("parser.kn", include_str!("../selfhost/parser.kn")),
        ] {
            std::fs::write(directory.join(name), source).unwrap();
        }
        std::fs::write(directory.join("dependency.kn"), "export let value = 1;").unwrap();
        Self(directory)
    }

    fn assert_acceptance(&self, source: &str, expected: bool) {
        let script = format!(
            "import \"parser.kn\" as parser; fn main() {{ let report = parser.parse({}, \"case.kn\"); assert(report[\"ok\"] == {}); }}",
            quoted(source), expected
        );
        let file = self.0.join("probe.kn");
        std::fs::write(&file, script).unwrap();
        let program = crate::frontend::compile(&file).unwrap();
        crate::runtime::run(&program).unwrap_or_else(|error| panic!("source {source:?}: {error}"));
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn quoted(source: &str) -> String {
    format!(
        "\"{}\"",
        source
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    )
}

#[test]
fn retained_parser_matches_bootstrap_acceptance() {
    let fixture = Fixture::create();
    let mut cases: Vec<String> = [
        "",
        ";",
        "{}",
        "let x; var y;",
        "let x = [1, true, \"世界\"];",
        "fn outer(x) { fn inner(y) { return x+y; } return inner; }",
        "if (true) if (false) ; else ;",
        "while (true) { if (false) return; }",
        "fn f(a,b){while(a){a=a-1;}return b;}",
        "a=b=c=1;",
        "object.member(1)[0].value;",
        "-9223372036854775808;",
        "0009223372036854775807;",
        "9223372036854775808;",
        "-09223372036854775808;",
        "-(9223372036854775808);",
        "fn f() {return;} export let x = 1;",
        "export var y;",
        "import \"dependency.kn\" as d; d.value;",
        "import \"dependency.kn\" as d",
        "{import \"dependency.kn\" as d;}",
        "if(true) export let x=1;",
        "export import \"dependency.kn\" as d;",
        "export ;",
        "return;",
        "fn f(a,a) {}",
        "fn f(a,) {}",
        "fn f( {}",
        "fn f() return;",
        "let = 1;",
        "let x=;",
        "let x=1",
        "[1,];",
        "f(1,);",
        "(a)=1;",
        "a.b=1;",
        "a[0]=1;",
        "a.;",
        "a[];",
        "f(;",
        "if true ;",
        "if (true) ; else",
        "while (true",
        "{",
        "}",
        "// comment\r\nlet x = \"text\\n\\t\\r\\\\\\\"\";",
        "\"bad\\q\";",
        "@",
        "[[], [1,2]][0];",
        "fn f() { {return 1;} }",
        "if (true) fn f(){}",
        "fn f() { export let x=1; }",
        "import \"x.txt\" as x;",
        "for (;;) { break; }",
        "for (var i = 0; i < 3; i = i + 1) { if (i == 1) continue; }",
        "for (x = 1; x < 2;) ;",
        "for (let i = 0;;) fn f() { return i; }",
        "while (true) { { break; } }",
        "break;",
        "continue;",
        "while (true) { fn f() { break; } }",
        "fn f() { for (;;) { return; } }",
        "for (;;) { } break;",
        "for (var i = 0; i < 3) { }",
        "for (var i = 0; i < 3; i = i + 1;) { }",
        "for (export let i = 0;;) { }",
        "for () { }",
        "while (true) { break }",
        "let break = 1;",
        "let m = {};",
        "let m = {\"a\": 1, \"b\": {\"c\": [2]}};",
        "{\"a\": 1};",
        "let m = {\"a\": 1,};",
        "let m = {\"a\" 1};",
        "let m = {\"a\": };",
        "let m = {: 1};",
        "let m = {\"a\": 1;",
        "f({})[0];",
        "a: 1;",
        "let x = 1.5;",
        "let x = -0.25e-3;",
        "let x = 1e5;",
        "let x = 1.;",
        "let x = .5;",
        "let x = 1e;",
        "let x = 1e+;",
        "let x = 1.5.2;",
        "let x = 1e999;",
        "let x = 1.5e3.y;",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    // Exercise each precedence pair without encoding the parser algorithm here.
    for left in ["+", "-", "*", "==", "&&", "||"] {
        for right in ["+", "*", "<", "==", "&&", "||"] {
            cases.push(format!("a {left} b {right} c;"));
        }
    }
    // Delete each character of a valid declaration to sample malformed boundaries.
    let seed = "fn f(x){return x+1;}";
    for index in 0..seed.len() {
        let mut changed = seed.to_owned();
        changed.remove(index);
        cases.push(changed);
    }
    for source in &cases {
        let input = fixture.0.join("case.kn");
        std::fs::write(&input, source).unwrap();
        let expected = crate::frontend::compile(Path::new(&input)).is_ok();
        fixture.assert_acceptance(source, expected);
    }
    assert_eq!(cases.len(), 145);
}

#[test]
fn parsing_does_not_resolve_or_execute_source() {
    let fixture = Fixture::create();
    fixture.assert_acceptance(
        "import \"not-present.kn\" as missing; while (true) {}",
        true,
    );
    let output = fixture.0.join("unrequested.bin");
    fixture.assert_acceptance(
        &format!(
            "file_write_bytes({}, bytes([1]));",
            quoted(&output.to_string_lossy())
        ),
        true,
    );
    assert!(!output.exists());
}
