//! ==========================================================================
//! KELORIN / Semantic compatibility acceptance
//!
//! File     : compiler/rust/semantic_acceptance.rs
//! Purpose  : Check .kn analysis against runtime binding behavior and builtins.
//! Boundary : This adapter supplies fixtures; semantic logic remains in .kn.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture(PathBuf);

impl Fixture {
    fn create() -> Self {
        let directory = std::env::temp_dir().join(format!(
            "kelorin-semantics-{}-{}",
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
            ("symbols.kn", include_str!("../selfhost/symbols.kn")),
            ("bindings.kn", include_str!("../selfhost/bindings.kn")),
            ("resolution.kn", include_str!("../selfhost/resolution.kn")),
            ("semantics.kn", include_str!("../selfhost/semantics.kn")),
            ("interfaces.kn", include_str!("../selfhost/interfaces.kn")),
        ] {
            std::fs::write(directory.join(name), source).unwrap();
        }
        Self(directory)
    }

    fn analyze(&self, source: &str, assertions: &str) {
        let script = format!(
            "import \"semantics.kn\" as semantics; fn main() {{ let report = semantics.analyze({}, \"case.kn\"); assert(report[\"ok\"]); {assertions} }}",
            quoted(source)
        );
        let path = self.0.join("analysis.kn");
        std::fs::write(&path, script).unwrap();
        let program = crate::frontend::compile(&path).unwrap();
        crate::runtime::run(&program)
            .unwrap_or_else(|error| panic!("analysis of {source:?}: {error}"));
    }

    fn execute(&self, source: &str, expected_error: Option<&str>) {
        let path = self.0.join("runtime.kn");
        std::fs::write(&path, source).unwrap();
        let program = crate::frontend::compile(&path).unwrap();
        match (crate::runtime::run(&program), expected_error) {
            (Ok(()), None) => {}
            (Err(error), Some(expected)) => {
                assert!(error.to_string().contains(expected), "{error}")
            }
            (result, expected) => {
                panic!("runtime of {source:?}: {result:?}, expected {expected:?}")
            }
        }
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
    )
}

#[test]
fn semantic_builtin_inventory_matches_runtime() {
    let fixture = Fixture::create();
    let mut assertions = format!(
        "assert(length(report[\"symbols\"]) == {});",
        crate::runtime::BUILTINS.len()
    );
    for (index, (name, arity)) in crate::runtime::BUILTINS.iter().enumerate() {
        assertions.push_str(&format!(
            "assert(report[\"symbols\"][{index}][\"name\"] == {}); assert(report[\"symbols\"][{index}][\"arity\"] == {arity}); assert(report[\"symbols\"][{index}][\"scope\"] == 0);",
            quoted(name)
        ));
    }
    fixture.analyze("", &assertions);
}

#[test]
fn semantic_analysis_preserves_dynamic_binding_behavior() {
    let fixture = Fixture::create();
    let cases = [
        (
            "let x=1; { fn f(){return x;} assert(f()==1); let x=2; assert(f()==2); }",
            None,
        ),
        ("fn f(){return later;} let later=2; assert(f()==2);", None),
        (
            "fn f(){return later;} f(); let later=2;",
            Some("undefined name"),
        ),
        ("if(true) let x=1; else let x=2; assert(x==1);", None),
        ("if(false) missing; fn unused(){return missing;}", None),
        ("let x=1; {let x=x+1; assert(x==2);} assert(x==1);", None),
        ("fn f(x){let x=2;} f(1);", Some("name already defined")),
        (
            "fn f(x){{let x=2;assert(x==2);} return x;} assert(f(1)==1);",
            None,
        ),
        (
            "var n=0; while(n<2) if(n==0){n=1;} else {let x=1; n=2;}",
            None,
        ),
        (
            "let i=9; for(var i=0;i<3;i=i+1){let i=5;if(i==5)continue;} assert(i==9);",
            None,
        ),
        ("for(var i=0;i<1;i=i+1){} i;", Some("undefined name")),
        ("for(let i=0;i<1;i=i+1){}", Some("immutable binding")),
        ("let x=1; x=2;", Some("immutable binding")),
        ("let x=x;", Some("undefined name")),
        (
            "fn f(n){if(n==0)return 0;return f(n-1);} assert(f(3)==0);",
            None,
        ),
    ];
    for (source, expected) in cases {
        fixture.analyze(
            source,
            "assert(report[\"complete\"]); assert(length(report[\"diagnostics\"]) == 0);",
        );
        fixture.execute(source, expected);
    }
}

#[test]
fn semantic_inspection_does_not_execute_or_load_input() {
    let fixture = Fixture::create();
    let target = fixture.0.join("must-not-exist.txt");
    let source = format!(
        "file_write_text({}, \"changed\"); import \"absent.kn\" as absent; absent.value;",
        quoted(target.to_str().unwrap())
    );
    fixture.analyze(&source, "assert(length(report[\"imports\"]) == 1); assert(report[\"imports\"][0][\"status\"] == \"pending\");");
    assert!(!target.exists());
    assert!(!fixture.0.join("absent.kn").exists());
}
