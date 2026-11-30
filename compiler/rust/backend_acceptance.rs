//! ==========================================================================
//! KELORIN / Compiler boundary acceptance
//!
//! File     : compiler/rust/backend_acceptance.rs
//! Purpose  : Compiler boundary acceptance.
//! Contract : Bounded operations with explicit validation and ownership.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::compiler_bridge::{invoke, Data};
use crate::frontend;

const BUNDLE: &[(&str, &str)] = &[(
    "entry.kn",
    r#"
fn echo(value){return value;}
fn cycle(){let items=[];list_append(items,items);return items;}
fn closure(){fn inner(){return 1;}return inner;}
fn fail(){assert(false);}
"#,
)];

#[test]
fn compiler_boundary_preserves_plain_data() {
    let program = frontend::compile_bundle(BUNDLE, "entry.kn").unwrap();
    let value = Data::List(vec![
        Data::Text("世界\t\n".into()),
        Data::Integer(i64::MIN),
        Data::Bytes(vec![0, 128, 255]),
        Data::Map(vec![("key".into(), Data::Boolean(true))]),
    ]);
    let result = invoke(&program, "echo", &[value]).unwrap();
    let list = result.list().unwrap();
    assert_eq!(list[0].text(), Some("世界\t\n"));
    assert!(matches!(list[1], Data::Integer(i64::MIN)));
    assert!(matches!(&list[2], Data::Bytes(bytes) if bytes == &[0,128,255]));
    assert!(matches!(list[3].field("key"), Some(Data::Boolean(true))));
}

#[test]
fn compiler_boundary_rejects_cycles_and_executable_values() {
    let program = frontend::compile_bundle(BUNDLE, "entry.kn").unwrap();
    assert!(invoke(&program, "cycle", &[])
        .unwrap_err()
        .message
        .contains("transfer limit"));
    assert!(invoke(&program, "closure", &[])
        .unwrap_err()
        .message
        .contains("plain data"));
    assert!(invoke(&program, "missing", &[])
        .unwrap_err()
        .message
        .contains("entry function"));
    assert!(invoke(&program, "fail", &[])
        .unwrap_err()
        .message
        .contains("assertion failed"));
}

#[test]
fn compiler_boundary_rejects_deep_input() {
    let program = frontend::compile_bundle(BUNDLE, "entry.kn").unwrap();
    let mut value = Data::Unit;
    for _ in 0..50 {
        value = Data::List(vec![value]);
    }
    assert!(invoke(&program, "echo", &[value])
        .unwrap_err()
        .message
        .contains("transfer limit"));
}

#[test]
fn embedded_compiler_has_no_filesystem_fallback() {
    static MISSING: &[(&str, &str)] = &[("entry.kn", "import \"unavailable.kn\" as other;")];
    let error = frontend::compile_bundle(MISSING, "entry.kn").unwrap_err();
    assert!(error
        .message
        .contains("embedded compiler module is not available"));
    static CYCLIC: &[(&str, &str)] = &[("entry.kn", "import \"entry.kn\" as own;")];
    assert!(frontend::compile_bundle(CYCLIC, "entry.kn")
        .unwrap_err()
        .message
        .contains("cyclic import"));
}

// Compiler-only resources must not increase ordinary application capacity.

#[test]
fn compiler_collection_capacity_is_isolated() {
    let program = frontend::compile_bundle(BUNDLE, "entry.kn").unwrap();
    let values = Data::List(vec![Data::Unit; 65537]);
    assert!(invoke(&program, "echo", &[values.clone()])
        .unwrap_err()
        .message
        .contains("collection size"));
    let result =
        crate::compiler_bridge::invoke_compiler(&program, "echo", &[values.clone()]).unwrap();
    assert_eq!(result.list().unwrap().len(), 65537);
    assert!(invoke(&program, "echo", &[values])
        .unwrap_err()
        .message
        .contains("collection size"));
}

#[test]
fn compiler_memory_budget_is_finite_and_separate() {
    use crate::program::{Budget, Diagnostic, MEMORY_LIMIT};
    let at = Diagnostic::new("budget", 1, 1, "");
    assert!(Budget::default().charge(MEMORY_LIMIT + 1, &at).is_err());
    let mut compiler = Budget::compiler();
    compiler.charge(512 * 1024 * 1024, &at).unwrap();
    assert!(compiler.charge(1, &at).is_err());
    assert!(Budget::default().charge(MEMORY_LIMIT + 1, &at).is_err());
}

#[test]
fn expanded_transfer_keeps_the_depth_boundary() {
    let program = frontend::compile_bundle(BUNDLE, "entry.kn").unwrap();
    let mut value = Data::Unit;
    for _ in 0..50 {
        value = Data::List(vec![value]);
    }
    assert!(
        crate::compiler_bridge::invoke_compiler(&program, "echo", &[value])
            .unwrap_err()
            .message
            .contains("transfer limit")
    );
}
