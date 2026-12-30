//! ==========================================================================
//! KELORIN / Tests
//!
//! File     : compiler/rust/tests.rs
//! Purpose  : Reject malformed records before execution and verify safe
//!            failures.
//! Scope    : Independent, general-purpose Kelorin development.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{program::*, runtime};
use std::io::Cursor;
fn fixture() -> Program {
    Program {
        constants: vec!["source.kn".into()],
        modules: vec![Module { path: 0, entry: 0 }],
        code: vec![Instruction {
            op: Op::Halt,
            operand: 0,
            line: 1,
            column: 1,
            module: 0,
        }],
        ..Program::default()
    }
}
fn serialized(p: &Program) -> Vec<u8> {
    let mut bytes = Vec::new();
    p.save(&mut bytes).unwrap();
    bytes
}
#[test]
fn valid_bytecode_runs() {
    let p = Program::load(&mut Cursor::new(serialized(&fixture())), "test").unwrap();
    runtime::run(&p).unwrap();
}
#[test]
fn malformed_records_are_rejected() {
    for variant in 1..=12 {
        let mut p = fixture();
        match variant {
            1 => p.modules[0].path = 1,
            2 => p.modules[0].entry = 1,
            3 => p.code[0].module = 1,
            4 => {
                p.code[0].op = Op::Import;
                p.code[0].operand = 1;
            }
            5 => {
                p.code[0].op = Op::Member;
                p.code[0].operand = 1;
            }
            6 => {
                p.code[0].op = Op::Export;
                p.code[0].operand = 1;
            }
            9 => {
                p.code[0].op = Op::List;
                p.code[0].operand = 257;
            }
            11 => {
                p.code[0].op = Op::Map;
                p.code[0].operand = 258;
            }
            12 => {
                p.code[0].op = Op::Map;
                p.code[0].operand = 1;
            }
            _ => {}
        }
        let mut bytes = serialized(&p);
        if variant == 7 || variant == 8 {
            bytes[25..29]
                .copy_from_slice(&(if variant == 7 { 0_u32 } else { 65_u32 }).to_le_bytes());
        }
        if variant == 10 {
            bytes[..8].copy_from_slice(b"KELBC003");
        }
        assert!(
            Program::load(&mut Cursor::new(bytes), "test").is_err(),
            "variant {variant}"
        );
    }
}
#[test]
fn every_truncation_is_rejected() {
    let bytes = serialized(&fixture());
    for end in 0..bytes.len() {
        assert!(
            Program::load(&mut Cursor::new(&bytes[..end]), "test").is_err(),
            "offset {end}"
        );
    }
}
#[test]
fn trailing_data_is_rejected() {
    let mut bytes = serialized(&fixture());
    bytes.push(0);
    assert!(Program::load(&mut Cursor::new(bytes), "test").is_err());
}
#[test]
fn invalid_utf8_and_nul_are_rejected() {
    for data in [
        vec![0],
        vec![0xff],
        vec![0xc0, 0x80],
        vec![0xed, 0xa0, 0x80],
    ] {
        assert!(!valid_text(&data));
    }
    assert!(valid_text("世界😀".as_bytes()));
}
#[test]
fn invalid_opcode_and_locations_are_rejected() {
    let original = serialized(&fixture());
    for (offset, value) in [(45, 41_u32), (53, 0), (57, 0)] {
        let mut bytes = original.clone();
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        assert!(Program::load(&mut Cursor::new(bytes), "test").is_err());
    }
}
#[test]
fn stack_scope_and_return_fail_without_panics() {
    for op in [Op::Pop, Op::Leave, Op::Return, Op::Index] {
        let mut p = fixture();
        p.code.insert(
            0,
            Instruction {
                op,
                operand: 0,
                line: 1,
                column: 1,
                module: 0,
            },
        );
        let loaded = Program::load(&mut Cursor::new(serialized(&p)), "test").unwrap();
        assert!(runtime::run(&loaded).is_err());
    }
}
// Execution must not trust a call's argument count or one fixed scope layout.
#[test]
fn unusual_calls_and_scopes_fail_without_panics() {
    let run = |constants: &[&str], code: &[(Op, usize)]| {
        let mut p = fixture();
        p.constants.extend(constants.iter().map(|c| c.to_string()));
        for (at, (op, operand)) in code.iter().enumerate() {
            let halt = p.code[at];
            p.code.insert(
                at,
                Instruction {
                    op: *op,
                    operand: *operand,
                    ..halt
                },
            );
        }
        let loaded = Program::load(&mut Cursor::new(serialized(&p)), "test").unwrap();
        runtime::run(&loaded).map_err(|e| e.message)
    };
    let names = ["length", "1", "x"];
    let list = (Op::List, 0);
    assert!(run(&names, &[(Op::Load, 1), list, (Op::Call, 1), (Op::Pop, 0)]).is_ok());
    assert!(
        run(&names, &[(Op::Load, 1), list, (Op::Call, 5), (Op::Pop, 0)])
            .unwrap_err()
            .contains("underflow")
    );
    // One path opens a scope and the other does not, so both use full lookup.
    let uneven = |flag| {
        [
            (flag, 0),
            (Op::JumpFalse, 3),
            (Op::Enter, 0),
            (Op::Int, 2),
            (Op::Var, 3),
            (Op::Load, 3),
            (Op::Pop, 0),
        ]
    };
    assert!(run(&names, &uneven(Op::True))
        .unwrap_err()
        .contains("unbalanced"));
    assert!(run(&names, &uneven(Op::False)).is_ok());
}
#[test]
fn excessive_counts_are_rejected() {
    let mut bytes = serialized(&fixture());
    bytes[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(Program::load(&mut Cursor::new(bytes), "test").is_err());
}
#[test]
fn memory_budget_rejects_overflow() {
    let mut b = Budget::default();
    let at = Diagnostic::new("test", 1, 1, "");
    b.charge(MEMORY_LIMIT, &at).unwrap();
    assert!(b.charge(1, &at).is_err());
    let mut b = Budget::default();
    assert!(b.charge(usize::MAX, &at).is_err());
}

#[cfg(unix)]
#[test]
fn source_and_bytecode_reject_nonregular_inputs() {
    use std::{
        fs,
        process::Command,
        time::{SystemTime, UNIX_EPOCH},
    };
    let folder = std::env::temp_dir().join(format!(
        "kelorin-input-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&folder).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(folder.clone());
    let fifo = folder.join("source.kn");
    assert!(Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success());
    for path in [&folder, &fifo] {
        for kind in ["source", "bytecode"] {
            let failure = open_input(path, kind).unwrap_err();
            assert!(failure.message.contains("regular file"));
        }
    }
    let file = folder.join("regular.kn");
    fs::write(&file, b"print(1);").unwrap();
    assert_eq!(read_source(&file).unwrap(), "print(1);");
}
