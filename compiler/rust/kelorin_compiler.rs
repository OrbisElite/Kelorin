//! ==========================================================================
//! KELORIN / Kelorin-authored compiler host
//!
//! File     : compiler/rust/kelorin_compiler.rs
//! Purpose  : Kelorin-authored compiler host.
//! Contract : Bounded operations with explicit validation and ownership.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::compiler_bridge::{self, Data};
use crate::program::{read_source, Diagnostic, Outcome, Program};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const COMPONENTS: &[(&str, &str)] = &[
    (
        "compiler_api.kn",
        include_str!("../selfhost/compiler_api.kn"),
    ),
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
    ("link_graph.kn", include_str!("../selfhost/link_graph.kn")),
    ("linker.kn", include_str!("../selfhost/linker.kn")),
    ("bytecode.kn", include_str!("../selfhost/bytecode.kn")),
    ("native_api.kn", include_str!("../selfhost/native_api.kn")),
    (
        "native_modules.kn",
        include_str!("../selfhost/native_modules.kn"),
    ),
    ("native_heap.kn", include_str!("../selfhost/native_heap.kn")),
    (
        "native_collector.kn",
        include_str!("../selfhost/native_collector.kn"),
    ),
    ("native_data.kn", include_str!("../selfhost/native_data.kn")),
    (
        "native_search.kn",
        include_str!("../selfhost/native_search.kn"),
    ),
    (
        "native_floats.kn",
        include_str!("../selfhost/native_floats.kn"),
    ),
    (
        "native_values.kn",
        include_str!("../selfhost/native_values.kn"),
    ),
    (
        "native_results.kn",
        include_str!("../selfhost/native_results.kn"),
    ),
    (
        "native_files.kn",
        include_str!("../selfhost/native_files.kn"),
    ),
    ("native_host.kn", include_str!("../selfhost/native_host.kn")),
    (
        "native_tasks.kn",
        include_str!("../selfhost/native_tasks.kn"),
    ),
    (
        "native_tls_host.kn",
        include_str!("../selfhost/native_tls_host.kn"),
    ),
    ("native_tls.kn", include_str!("../selfhost/native_tls.kn")),
    ("native_maps.kn", include_str!("../selfhost/native_maps.kn")),
    (
        "native_support.kn",
        include_str!("../selfhost/native_support.kn"),
    ),
    (
        "native_expressions.kn",
        include_str!("../selfhost/native_expressions.kn"),
    ),
    (
        "native_runtime.kn",
        include_str!("../selfhost/native_runtime.kn"),
    ),
];

fn components() -> Outcome<&'static Program> {
    static COMPILED: OnceLock<Outcome<Program>> = OnceLock::new();
    COMPILED
        .get_or_init(|| crate::frontend::compile_bundle(COMPONENTS, "compiler_api.kn"))
        .as_ref()
        .map_err(Clone::clone)
}

fn failure(path: &str, message: &str) -> Diagnostic {
    Diagnostic::new(path, 1, 1, message)
}

fn path_text(path: &Path) -> Outcome<String> {
    let name = path
        .to_str()
        .ok_or_else(|| failure("compiler", "module path must be UTF-8"))?;
    if name.len() > 4096 {
        return Err(failure(name, "compiler path exceeds 4096 bytes"));
    }
    Ok(name.to_owned())
}

fn detail(report: &Data, key: &str) -> Option<String> {
    report.field(key).and_then(Data::text).map(str::to_owned)
}

fn report_error(report: &Data, path: &str) -> Diagnostic {
    let diagnostic = report
        .field("diagnostics")
        .and_then(Data::list)
        .and_then(|items| items.first())
        .unwrap_or(report);
    let line = match diagnostic.field("line") {
        Some(Data::Integer(n)) if *n > 0 => *n as u32,
        _ => 1,
    };
    let column = match diagnostic.field("column") {
        Some(Data::Integer(n)) if *n > 0 => *n as u32,
        _ => 1,
    };
    let end_line = match diagnostic.field("end_line") {
        Some(Data::Integer(n)) if *n > 0 => *n as u32,
        _ => line,
    };
    let end_column = match diagnostic.field("end_column") {
        Some(Data::Integer(n)) if *n > 0 => *n as u32,
        _ => column,
    };
    let message =
        detail(diagnostic, "message").unwrap_or_else(|| "compiler component rejected input".into());
    let code = detail(diagnostic, "code").unwrap_or_else(|| "compiler_component".into());
    // Human Display stays `path:line:col: error: code: message` for existing tests.
    Diagnostic::new(path, line, column, format!("{code}: {message}"))
        .with_code(code)
        .with_span(end_line, end_column)
}

pub struct Compilation {
    pub program: Program,
    pub bytes: Vec<u8>,
}

// Source is data. Discovery follows imports reported by the Kelorin parser.
// Canonical identities deduplicate aliases; relocation and bytes stay in .kn.

#[derive(Clone)]
struct SourceUnit {
    path: String,
    source: String,
    imports: Vec<String>,
}
struct Snapshot {
    units: Vec<SourceUnit>,
    edges: Vec<Data>,
}

fn invoke(compiler: &Program, operation: &str, args: &[Data], expanded: bool) -> Outcome<Data> {
    if expanded {
        compiler_bridge::invoke_compiler(compiler, &format!("{operation}_compiler"), args)
    } else {
        compiler_bridge::invoke(compiler, operation, args)
    }
}

pub fn compile(entry: &Path) -> Outcome<Compilation> {
    Ok(discover(entry, components()?)?.0)
}

// Building always uses the expanded profile of capacity.kn. Inspection requests
// keep the ordinary profile.

const MODULE_SOURCE_LIMIT: usize = 65_536;
const TOTAL_SOURCE_LIMIT: usize = 1_048_576;
const MODULE_LIMIT: usize = 64;

fn discover(entry: &Path, compiler: &Program) -> Outcome<(Compilation, Snapshot)> {
    let resolved = std::fs::canonicalize(entry).map_err(|e| {
        failure(
            &entry.to_string_lossy(),
            &format!("cannot resolve source: {e}"),
        )
    })?;
    let mut paths: Vec<PathBuf> = vec![resolved.clone()];
    let mut indices = HashMap::from([(resolved, 0)]);
    let mut modules = Vec::new();
    let mut edges = Vec::new();
    let mut units = Vec::new();
    let mut total = 0;
    let mut index = 0;
    while index < paths.len() {
        let path = paths[index].clone();
        let name = path_text(&path)?;
        let source = read_source(&path)?;
        total += source.len();
        if source.len() > MODULE_SOURCE_LIMIT || total > TOTAL_SOURCE_LIMIT {
            return Err(failure(
                &name,
                "Kelorin compiler source limit exceeded for the selected profile",
            ));
        }
        let report = invoke(
            compiler,
            "lower",
            &[Data::Text(source.clone()), Data::Text(name.clone())],
            true,
        )?;
        if !matches!(report.field("ok"), Some(Data::Boolean(true))) {
            return Err(report_error(&report, &name));
        }
        let module = report
            .field("module")
            .ok_or_else(|| failure(&name, "missing lowered module"))?
            .clone();
        let imports = module
            .field("imports")
            .and_then(Data::list)
            .ok_or_else(|| failure(&name, "missing symbolic imports"))?;
        let mut row = Vec::new();
        for import in imports {
            let relative = import
                .text()
                .ok_or_else(|| failure(&name, "invalid symbolic import"))?;
            let parent = path
                .parent()
                .ok_or_else(|| failure(&name, "module has no parent directory"))?;
            let target = std::fs::canonicalize(parent.join(relative))
                .map_err(|e| failure(&name, &format!("cannot resolve import '{relative}': {e}")))?;
            let target_id = if let Some(id) = indices.get(&target) {
                *id
            } else {
                if paths.len() >= MODULE_LIMIT {
                    return Err(failure(
                        &name,
                        "Kelorin compiler module limit exceeded for the selected profile",
                    ));
                }
                let id = paths.len();
                indices.insert(target.clone(), id);
                paths.push(target);
                id
            };
            row.push(Data::Integer(target_id as i64));
        }
        units.push(SourceUnit {
            path: name,
            source,
            imports: imports
                .iter()
                .map(|v| v.text().unwrap_or("").to_owned())
                .collect(),
        });
        modules.push(module);
        edges.push(Data::List(row));
        index += 1;
    }
    let name = path_text(&paths[0])?;
    let compilation = emit(compiler, modules, &edges, &name, true)?;
    Ok((compilation, Snapshot { units, edges }))
}

fn emit(
    compiler: &Program,
    modules: Vec<Data>,
    edges: &[Data],
    name: &str,
    expanded: bool,
) -> Outcome<Compilation> {
    let report = invoke(
        compiler,
        "emit",
        &[Data::List(modules), Data::List(edges.to_vec())],
        expanded,
    )?;
    if !matches!(report.field("ok"), Some(Data::Boolean(true))) {
        return Err(report_error(&report, &name));
    }
    let bytes = match report.field("bytes") {
        Some(Data::Bytes(value)) => value.clone(),
        _ => return Err(failure(&name, "compiler did not return bytecode")),
    };
    let program = Program::load(&mut bytes.as_slice(), &name)?;
    Ok(Compilation { program, bytes })
}

// Rebuild from captured source bytes and identities, never from a second disk
// traversal. Import agreement protects graph meaning across generations.

fn reproduce(compiler: &Program, snapshot: &Snapshot) -> Outcome<Compilation> {
    let mut modules = Vec::new();
    for unit in &snapshot.units {
        let report = compiler_bridge::invoke_compiler(
            compiler,
            "lower_snapshot",
            &[
                Data::Text(unit.source.clone()),
                Data::Text(unit.path.clone()),
                Data::List(unit.imports.iter().cloned().map(Data::Text).collect()),
            ],
        )?;
        if !matches!(report.field("ok"), Some(Data::Boolean(true))) {
            return Err(report_error(&report, &unit.path));
        }
        let module = report
            .field("module")
            .ok_or_else(|| failure(&unit.path, "missing lowered module"))?;
        modules.push(module.clone());
    }
    emit(
        compiler,
        modules,
        &snapshot.edges,
        &snapshot.units[0].path,
        true,
    )
}

// Each loaded generation compiles the next. Exact byte equality is required
// before the resulting compiler can be delivered as verified output.

pub fn verify_generations(directory: &Path, artifact: Option<&Path>) -> Outcome<Compilation> {
    let entry = directory.join("compiler_api.kn");
    println!("Building compiler generation 1 from the source snapshot...");
    let loaded;
    let seed = if let Some(path) = artifact {
        loaded = load_compiler(path)?;
        &loaded
    } else {
        components()?
    };
    let (first, snapshot) = discover(&entry, seed)?;
    println!(
        "Generation 1: {} modules, {} bytecode bytes",
        snapshot.units.len(),
        first.bytes.len()
    );
    let second = reproduce(&first.program, &snapshot)?;
    if first.bytes != second.bytes {
        return Err(failure("selfhost", "compiler generations 1 and 2 differ"));
    }
    println!("Generation 2 matches generation 1 byte-for-byte.");
    let third = reproduce(&second.program, &snapshot)?;
    if second.bytes != third.bytes {
        return Err(failure("selfhost", "compiler generations 2 and 3 differ"));
    }
    println!("Generation 3 matches generation 2 byte-for-byte.");
    println!("Compiler self-compilation verified; execution still uses the host runtime.");
    Ok(third)
}

// A saved compiler compiles new source without rebuilding its components.
// The bytecode loader validates the selected executable artifact first.

pub fn compile_with_bytecode(entry: &Path, artifact: &Path) -> Outcome<Compilation> {
    let compiler = load_compiler(artifact)?;
    Ok(discover(entry, &compiler)?.0)
}

pub fn build_generation(directory: &Path, output: &Path, artifact: Option<&Path>) -> Outcome<()> {
    // Fail early for existing destinations; create_new below also closes races.

    if std::fs::symlink_metadata(output).is_ok() {
        return Err(failure(
            &output.to_string_lossy(),
            "output already exists or cannot be created",
        ));
    }
    let compiled = verify_generations(directory, artifact)?;
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(|_| {
            failure(
                &output.to_string_lossy(),
                "output already exists or cannot be created",
            )
        })?;
    file.write_all(&compiled.bytes)
        .and_then(|_| file.flush())
        .map_err(|_| {
            failure(
                &output.to_string_lossy(),
                "cannot write compiler bytecode; a partial new file may remain",
            )
        })?;
    println!("Verified compiler bytecode written successfully.");
    Ok(())
}

fn load_compiler(artifact: &Path) -> Outcome<Program> {
    let mut file = crate::program::open_input(artifact, "compiler bytecode")?;
    Program::load(&mut file, &artifact.to_string_lossy())
}

#[cfg(test)]
mod generation_acceptance {
    use super::*;

    #[test]
    fn expanded_frontend_capacity_is_local_to_each_invocation() {
        let compiler = components().unwrap();
        let args = [
            Data::Text("1;".repeat(300)),
            Data::Text("capacity.kn".into()),
        ];
        let ordinary = invoke(compiler, "lower", &args, false).unwrap();
        assert!(!matches!(ordinary.field("ok"), Some(Data::Boolean(true))));
        assert!(report_error(&ordinary, "capacity.kn")
            .message
            .contains("node_limit"));
        let expanded = invoke(compiler, "lower", &args, true).unwrap();
        assert!(matches!(expanded.field("ok"), Some(Data::Boolean(true))));
        let again = invoke(compiler, "lower", &args, false).unwrap();
        assert!(report_error(&again, "capacity.kn")
            .message
            .contains("node_limit"));
        let oversized = [Data::Text(" ".repeat(65537)), Data::Text("large.kn".into())];
        let report = invoke(compiler, "lower", &oversized, true).unwrap();
        assert!(report_error(&report, "large.kn")
            .message
            .contains("source_limit"));
    }

    #[test]
    fn reproduction_uses_snapshot_bytes_and_rejects_changed_imports() {
        // No source file exists at this path. Reproduction must use the snapshot.

        let snapshot = Snapshot {
            units: vec![SourceUnit {
                path: "snapshot-only.kn".into(),
                source: "fn main() { print(7); }".into(),
                imports: vec![],
            }],
            edges: vec![Data::List(vec![])],
        };
        let result = reproduce(components().unwrap(), &snapshot).unwrap();
        assert!(!result.bytes.is_empty());
        let mismatch = Snapshot {
            units: vec![SourceUnit {
                imports: vec!["unexpected.kn".into()],
                ..snapshot.units[0].clone()
            }],
            edges: vec![Data::List(vec![])],
        };
        match reproduce(components().unwrap(), &mismatch) {
            Err(error) => assert!(error.message.contains("changed the import graph")),
            Ok(_) => panic!("changed imports were accepted"),
        }
    }
}

// Native planning and emission run in the selected .kn compiler.
// The host validates the returned contract before invoking an assembler.

pub fn native_assembly(source: &Path, target: &str, artifact: Option<&Path>) -> Outcome<String> {
    native_assembly_mode(source, target, artifact, false)
}

pub fn native_assembly_mode(
    source: &Path,
    target: &str,
    artifact: Option<&Path>,
    compiler_runtime: bool,
) -> Outcome<String> {
    let loaded;
    let compiler = if let Some(path) = artifact {
        loaded = load_compiler(path)?;
        &loaded
    } else {
        components()?
    };
    let entry = std::fs::canonicalize(source).map_err(|e| {
        failure(
            &source.to_string_lossy(),
            &format!("cannot resolve source: {e}"),
        )
    })?;
    let mut paths = vec![entry.clone()];
    let mut identities = HashMap::from([(entry, 0)]);
    let mut units = Vec::new();
    let mut edges = Vec::new();
    let mut total = 0usize;
    let mut index = 0;
    while index < paths.len() {
        let path = &paths[index];
        let name = path_text(path)?;
        let source = read_source(path)?;
        total += source.len();
        if source.len() > MODULE_SOURCE_LIMIT || total > TOTAL_SOURCE_LIMIT {
            return Err(failure(&name, "native graph source limit exceeded"));
        }
        let report = compiler_bridge::invoke_compiler(
            compiler,
            "native_imports",
            &[Data::Text(source.clone()), Data::Text(name.clone())],
        )?;
        if !matches!(report.field("ok"), Some(Data::Boolean(true))) {
            return Err(report_error(&report, &name));
        }
        let imports = report
            .field("imports")
            .and_then(Data::list)
            .ok_or_else(|| failure(&name, "native compiler did not return imports"))?;
        if imports.len() > 256 {
            return Err(failure(&name, "native import count exceeds 256 per module"));
        }
        let parent = path
            .parent()
            .ok_or_else(|| failure(&name, "source has no parent"))?
            .to_path_buf();
        let mut row = Vec::new();
        for import in imports {
            let relative = import
                .text()
                .ok_or_else(|| failure(&name, "invalid native import"))?;
            let relative_path = Path::new(relative);
            if relative_path.is_absolute()
                || !relative.ends_with(".kn")
                || relative.contains(['\\', ':', '\0', '\n', '\r'])
            {
                return Err(failure(&name, "native imports require relative .kn paths"));
            }
            let target_path = std::fs::canonicalize(parent.join(relative_path))
                .map_err(|e| failure(&name, &format!("cannot resolve import '{relative}': {e}")))?;
            let target_id = if let Some(id) = identities.get(&target_path) {
                *id
            } else {
                if paths.len() >= MODULE_LIMIT {
                    return Err(failure(&name, "native graph exceeds 64 modules"));
                }
                let id = paths.len();
                identities.insert(target_path.clone(), id);
                paths.push(target_path);
                id
            };
            row.push(Data::Integer(target_id as i64));
        }
        units.push(Data::Map(vec![
            ("source".into(), Data::Text(source)),
            ("path".into(), Data::Text(name)),
        ]));
        edges.push(Data::List(row));
        index += 1;
    }
    let name = path_text(&paths[0])?;
    let report = compiler_bridge::invoke_compiler(
        compiler,
        if compiler_runtime {
            "native_compiler_graph"
        } else {
            "native_graph"
        },
        &[
            Data::List(units),
            Data::List(edges),
            Data::Text(target.into()),
        ],
    )?;
    if !matches!(report.field("ok"), Some(Data::Boolean(true))) {
        let diagnostic_path = report
            .field("diagnostics")
            .and_then(Data::list)
            .and_then(|items| items.first())
            .and_then(|item| item.field("path"))
            .and_then(Data::text)
            .unwrap_or(&name);
        return Err(report_error(&report, diagnostic_path));
    }
    if !matches!(report.field("profile"), Some(Data::Integer(3)))
        || report.field("target").and_then(Data::text) != Some(target)
    {
        return Err(failure(&name, "invalid native compiler contract"));
    }
    if compiler_runtime && !matches!(report.field("compiler_runtime"), Some(Data::Boolean(true))) {
        return Err(failure(&name, "invalid compiler runtime contract"));
    }
    let assembly_limit = if compiler_runtime {
        8_388_608
    } else {
        1_048_576
    };
    let parts = report
        .field("assembly_parts")
        .and_then(Data::list)
        .ok_or_else(|| failure(&name, "native compiler did not return assembly fragments"))?;
    let mut assembly = String::new();
    for part in parts {
        let text = part
            .text()
            .ok_or_else(|| failure(&name, "invalid native assembly fragment"))?;
        if text.as_bytes().contains(&0) || text.len() >= assembly_limit - assembly.len() {
            return Err(failure(&name, "invalid native assembly size or encoding"));
        }
        assembly.push_str(text);
        assembly.push('\n');
    }
    Ok(assembly)
}
