//! ==========================================================================
//! KELORIN / Main
//!
//! File     : compiler/rust/main.rs
//! Purpose  : Provide the source, bytecode, and local-project workflows.
//! Scope    : Independent, general-purpose Kelorin development.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

#![forbid(unsafe_code)]
mod compiler_bridge;
mod data;
mod format;
mod frontend;
mod identity;
mod io;
mod kelorin_compiler;
mod lsp;
mod native;
mod navigate;
mod program;
mod project;
mod runtime;
mod sha256;
use program::*;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};
const USAGE:&str="Kelorin\n  kelorin run program.kn [-- arguments...]\n  kelorin check program.kn\n  kelorin compile program.kn -o program.kbc\n  kelorin execute program.kbc [-- arguments...]\n  kelorin format program.kn [--check]\n  kelorin native check program.kn\n  kelorin native build program.kn -o program\n  kelorin native emit program.kn --target=x86_64-macos -o program.s\n  kelorin lsp\n  kelorin identity [--json]\n  kelorin init directory\n  kelorin selfhost verify compiler/selfhost\n  kelorin selfhost native compiler/native/main.kn -o kelorin-native\n  kelorin selfhost build compiler/selfhost -o compiler.kbc\n  kelorin project run|check|test directory\n  kelorin project build directory -o program.kbc\n  kelorin project native directory -o program\nPrefix source/project commands with --compiler=kelorin to select the bounded .kn compiler.\nUse --compiler-bytecode=compiler.kbc to select a saved compiler generation.\nUse --diagnostic-format=json for machine-readable failures.\nProject commands use the selected directory as their working directory.";

fn write_bytecode_atomic(path: &Path, bytes: &[u8], at: &str) -> Outcome<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let staging = parent.join(format!(
        ".kelorin-bytecode-{}.tmp",
        std::process::id()
    ));
    let _ = fs::remove_file(&staging);
    {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&staging)
            .map_err(|_| Diagnostic::new(at, 1, 1, "cannot create bytecode staging"))?;
        f.write_all(bytes)
            .and_then(|_| f.flush())
            .map_err(|_| {
                let _ = fs::remove_file(&staging);
                Diagnostic::new(at, 1, 1, "cannot write bytecode")
            })?;
    }
    // hard_link refuses an existing destination (no TOCTOU overwrite via rename).
    match fs::hard_link(&staging, path) {
        Ok(()) => {
            let _ = fs::remove_file(&staging);
            Ok(())
        }
        Err(_) => {
            let _ = fs::remove_file(&staging);
            Err(Diagnostic::new(
                at,
                1,
                1,
                "output already exists or cannot be published",
            ))
        }
    }
}
enum Compiler {
    Bootstrap,
    Kelorin,
    Bytecode(std::path::PathBuf),
}

impl Compiler {
    fn artifact(&self) -> Option<&Path> {
        if let Self::Bytecode(path) = self {
            Some(path)
        } else {
            None
        }
    }
}

fn process(source: &str, output: Option<&str>, run: bool, compiler: &Compiler) -> Outcome<()> {
    let compiled = match compiler {
        Compiler::Bootstrap => None,
        Compiler::Kelorin => Some(kelorin_compiler::compile(Path::new(source))?),
        Compiler::Bytecode(artifact) => Some(kelorin_compiler::compile_with_bytecode(
            Path::new(source),
            artifact,
        )?),
    };
    let native;
    let p = if let Some(value) = &compiled {
        &value.program
    } else {
        native = frontend::compile(Path::new(source))?;
        &native
    };
    if run {
        runtime::run(&p)?
    } else if let Some(path) = output {
        let at = &p.constants[p.modules[0].path];
        if let Some(value) = &compiled {
            write_bytecode_atomic(Path::new(path), &value.bytes, at)?;
        } else {
            let mut bytes = Vec::new();
            p.save(&mut bytes)
                .map_err(|_| Diagnostic::new(at, 1, 1, "cannot serialize bytecode"))?;
            write_bytecode_atomic(Path::new(path), &bytes, at)?;
        }
    }
    Ok(())
}
fn dispatch(args: &[String], compiler: &Compiler) -> Outcome<()> {
    match args {
        [a, action, source, flag, output]
            if a == "selfhost" && action == "native" && flag == "-o" =>
        {
            native::process_mode(
                Path::new(source),
                Path::new(output),
                false,
                None,
                compiler.artifact(),
                true,
            )
        }
        [action, source, separator, rest @ ..] if action == "run" && separator == "--" => {
            let compiled = match compiler {
                Compiler::Bootstrap => frontend::compile(Path::new(source))?,
                Compiler::Kelorin => kelorin_compiler::compile(Path::new(source))?.program,
                Compiler::Bytecode(artifact) => {
                    kelorin_compiler::compile_with_bytecode(Path::new(source), artifact)?.program
                }
            };
            runtime::run_with_arguments(&compiled, rest)
        }
        [a, action, path] if a == "native" && action == "check" => {
            native::check(Path::new(path), None, compiler.artifact())
        }
        [a, action, path, target]
            if a == "native" && action == "check" && target.starts_with("--target=") =>
        {
            native::check(
                Path::new(path),
                target.strip_prefix("--target="),
                compiler.artifact(),
            )
        }
        [a, action, directory, flag, out]
            if a == "project" && action == "native" && flag == "-o" =>
        {
            let (entry, _) = project::open(directory)?;
            project::verify_lock_if_present()?;
            native::process(
                Path::new(&entry),
                Path::new(out),
                false,
                None,
                compiler.artifact(),
            )
        }
        [a, action, path, flag, out]
            if a == "native" && matches!(action.as_str(), "emit" | "build") && flag == "-o" =>
        {
            native::process(
                Path::new(path),
                Path::new(out),
                action == "emit",
                None,
                compiler.artifact(),
            )
        }
        [a, action, path, target, flag, out]
            if a == "native" && matches!(action.as_str(), "emit" | "build") && flag == "-o" =>
        {
            native::process(
                Path::new(path),
                Path::new(out),
                action == "emit",
                target.strip_prefix("--target="),
                compiler.artifact(),
            )
        }
        [a, action, directory] if a == "selfhost" && action == "verify" => {
            kelorin_compiler::verify_generations(Path::new(directory), compiler.artifact())
                .map(|_| ())
        }
        [a, action, directory, flag, out]
            if a == "selfhost" && action == "build" && flag == "-o" =>
        {
            kelorin_compiler::build_generation(
                Path::new(directory),
                Path::new(out),
                compiler.artifact(),
            )
        }
        [a, path] if a == "init" => project::init(path),
        [a] if a == "lsp" => lsp::serve(),
        [a, path] if a == "run" || a == "check" => process(path, None, a == "run", compiler),
        [a, path, separator, rest @ ..] if a == "execute" && separator == "--" => {
            let mut f = open_input(Path::new(path), "bytecode")?;
            let p = Program::load(&mut f, path)?;
            runtime::run_with_arguments(&p, rest)
        }
        [a, path] if a == "execute" => {
            let mut f = open_input(Path::new(path), "bytecode")?;
            let p = Program::load(&mut f, path)?;
            runtime::run(&p)
        }
        [a, path, flag, out] if a == "compile" && flag == "-o" => {
            process(path, Some(out), false, compiler)
        }
        [a, path] if a == "format" => {
            let changed = format::format_file(Path::new(path), false)?;
            if changed {
                println!("Formatted {path}");
            }
            Ok(())
        }
        [a, path, flag] if a == "format" && flag == "--check" => {
            format::format_file(Path::new(path), true).map(|_| ())
        }
        [a, flag, path] if a == "format" && flag == "--check" => {
            format::format_file(Path::new(path), true).map(|_| ())
        }
        [a, action, directory] if a == "project" => {
            let (entry, test) = project::open(directory)?;
            project::verify_lock_if_present()?;
            if action == "check" {
                let mut failures = Vec::new();
                if let Err(error) = process(&entry, None, false, compiler) {
                    failures.push(error);
                }
                if let Err(error) = process(&test, None, false, compiler) {
                    failures.push(error);
                }
                match failures.len() {
                    0 => Ok(()),
                    1 => Err(failures.remove(0)),
                    _ => {
                        let primary = failures.remove(0);
                        let mut related = failures;
                        related.insert(0, primary.clone());
                        Err(Diagnostic::new(
                            "kelorin",
                            1,
                            1,
                            format!("{} diagnostic failures", related.len()),
                        )
                        .with_code("diagnostic_aggregate")
                        .with_related(related))
                    }
                }
            } else {
                process(
                    if action == "test" { &test } else { &entry },
                    None,
                    true,
                    compiler,
                )
            }
        }
        [a, action, directory, flag, out]
            if a == "project" && action == "build" && flag == "-o" =>
        {
            let (entry, _) = project::open(directory)?;
            project::verify_lock_if_present()?;
            process(&entry, Some(out), false, compiler)
        }
        _ => Err(Diagnostic::new("kelorin", 1, 1, "invalid command")),
    }
}
fn main() {
    let mut args = Vec::new();
    for argument in std::env::args_os().skip(1) {
        match argument.into_string() {
            Ok(value) => args.push(value),
            Err(_) => {
                eprintln!("kelorin:1:1: error: process arguments must be valid UTF-8");
                std::process::exit(2);
            }
        }
    }
    let mut json_diagnostics = false;
    if let Some(index) = args
        .iter()
        .position(|arg| arg == "--diagnostic-format=json")
    {
        args.remove(index);
        json_diagnostics = true;
    }
    let compiler = if args.first().map(String::as_str) == Some("--compiler=kelorin") {
        args.remove(0);
        Compiler::Kelorin
    } else if let Some(path) = args
        .first()
        .and_then(|arg| arg.strip_prefix("--compiler-bytecode="))
    {
        // Resolve before a project command changes its working directory.

        let resolved = std::fs::canonicalize(path);
        args.remove(0);
        match resolved {
            Ok(path) => Compiler::Bytecode(path),
            Err(error) => {
                eprintln!("compiler:1:1: error: cannot resolve compiler bytecode: {error}");
                std::process::exit(1);
            }
        }
    } else {
        Compiler::Bootstrap
    };
    if args == ["--version"] {
        println!("{}", identity::version_line());
        return;
    }
    if args == ["--help"] {
        println!("{USAGE}");
        return;
    }
    if args == ["identity"] {
        println!("{}", identity::version_line());
        return;
    }
    if args == ["identity", "--json"] {
        println!("{}", identity::identity_json());
        return;
    }
    let valid = match args.as_slice() {
        [action, _, separator, ..]
            if matches!(action.as_str(), "run" | "execute") && separator == "--" =>
        {
            true
        }
        [a] => a == "lsp",
        [a, _] => matches!(a.as_str(), "run" | "check" | "execute" | "init" | "format"),
        [a, x, y] if a == "format" && (x == "--check" || y == "--check") => true,
        [a, action, flag, option] => {
            (a == "compile" && flag == "-o")
                || (a == "native" && action == "check" && option.starts_with("--target="))
        }
        [a, action, _] => {
            (a == "project" && matches!(action.as_str(), "run" | "check" | "test"))
                || (a == "selfhost" && action == "verify")
                || (a == "native" && action == "check")
        }
        [a, action, _, flag, _] => {
            ((a == "project" || a == "selfhost") && action == "build" && flag == "-o")
                || (a == "project" && action == "native" && flag == "-o")
                || (a == "selfhost" && action == "native" && flag == "-o")
                || (a == "native" && matches!(action.as_str(), "emit" | "build") && flag == "-o")
        }
        [a, action, _, target, flag, _] => {
            a == "native"
                && matches!(action.as_str(), "emit" | "build")
                && target.starts_with("--target=")
                && flag == "-o"
        }
        _ => false,
    };
    if !valid {
        eprintln!("{USAGE}");
        std::process::exit(2)
    }
    // A bounded worker stack keeps frontend recursion predictable across hosts.
    let worker = std::thread::Builder::new()
        .name("kelorin".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(move || dispatch(&args, &compiler));
    match worker {
        Ok(thread) => match thread.join() {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                if json_diagnostics {
                    eprintln!("{}", e.to_json());
                } else {
                    for item in e.flatten() {
                        eprintln!("{item}");
                    }
                }
                std::process::exit(1)
            }
            Err(_) => {
                eprintln!("kelorin:1:1: error: internal compiler failure");
                std::process::exit(1)
            }
        },
        Err(e) => {
            eprintln!("kelorin:1:1: error: cannot start compiler: {e}");
            std::process::exit(1)
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod syntax_acceptance;

#[cfg(test)]
mod semantic_acceptance;

#[cfg(test)]
mod ir_acceptance;

#[cfg(test)]
mod backend_acceptance;
