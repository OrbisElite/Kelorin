//! ==========================================================================
//! KELORIN / Native host boundary
//!
//! File     : compiler/rust/native.rs
//! Purpose  : Assemble, link, and atomically publish language-authored output.
//! Contract : Explicit targets, argument arrays, private staging, no replacement.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::check;
use crate::program::{Diagnostic, Outcome};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

fn error(path: &Path, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(&path.to_string_lossy(), 1, 1, message)
}

fn host_target() -> Option<&'static str> {
    match (std::env::consts::ARCH, std::env::consts::OS) {
        ("x86_64", "linux") => Some("x86_64-linux"),
        ("x86_64", "macos") => Some("x86_64-macos"),
        _ => None,
    }
}

struct Staging(PathBuf);
impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn staging(parent: &Path) -> Outcome<Staging> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    for _ in 0..128 {
        let path = parent.join(format!(
            ".kelorin-native-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&path) {
            Ok(()) => return Ok(Staging(path)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(error(parent, format!("cannot stage native output: {e}"))),
        }
    }
    Err(error(parent, "cannot reserve native staging directory"))
}

pub fn process(
    source: &Path,
    output: &Path,
    assembly_only: bool,
    selected: Option<&str>,
    artifact: Option<&Path>,
) -> Outcome<()> {
    process_mode(source, output, assembly_only, selected, artifact, false)
}

pub fn process_mode(
    source: &Path,
    output: &Path,
    assembly_only: bool,
    selected: Option<&str>,
    artifact: Option<&Path>,
    compiler_runtime: bool,
) -> Outcome<()> {
    let target = selected.or(host_target()).ok_or_else(|| {
        error(
            source,
            "native host is unsupported; use emit with an explicit target",
        )
    })?;
    if !matches!(target, "x86_64-linux" | "x86_64-macos") {
        return Err(error(source, "unsupported native target"));
    }
    if !assembly_only && Some(target) != host_target() {
        return Err(error(
            source,
            "native build requires the matching target host; cross-target emit is available",
        ));
    }
    if fs::symlink_metadata(output).is_ok() {
        return Err(error(output, "output already exists or cannot be created"));
    }
    let text =
        crate::kelorin_compiler::native_assembly_mode(source, target, artifact, compiler_runtime)?;
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = fs::canonicalize(parent)
        .map_err(|e| error(output, format!("cannot resolve output directory: {e}")))?;
    let stage = staging(&parent)?;
    let assembly = stage.0.join("program.s");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&assembly)
        .map_err(|e| error(output, format!("cannot stage assembly: {e}")))?;
    file.write_all(text.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|e| error(output, format!("cannot write assembly: {e}")))?;
    drop(file);
    let executable = stage.0.join("program");
    let publish = if assembly_only {
        &assembly
    } else {
        let tool = std::env::var_os("KELORIN_NATIVE_CC").unwrap_or_else(|| "cc".into());
        let mut command = Command::new(tool);
        if target == "x86_64-macos" {
            command.args(["-arch", "x86_64", "-Wl,-no_uuid"]);
        } else {
            command.args(["-Wl,--build-id=none"]);
        }
        command.arg(&assembly).arg("-o").arg(&executable);
        // Older hosts keep the dynamic loader functions, which only programs with
        // TLS call, outside the C library.
        if target == "x86_64-linux" && text.contains("dlopen") {
            command.args(["-Wl,--as-needed", "-ldl"]);
        }
        let result = command
            .status()
            .map_err(|e| error(output, format!("cannot start native assembler/linker: {e}")))?;
        if !result.success() {
            return Err(error(
                output,
                "native assembler/linker failed; destination was not created",
            ));
        }
        if !fs::metadata(&executable)
            .map(|m| m.is_file() && m.len() > 0)
            .unwrap_or(false)
        {
            return Err(error(output, "native linker did not create an executable"));
        }
        &executable
    };
    // Hard-link publication is atomic and refuses existing files and symlinks.
    // Staging is on the destination filesystem; no copy fallback weakens this rule.

    fs::hard_link(publish, output).map_err(|e| {
        error(
            output,
            format!("output already exists or cannot be published: {e}"),
        )
    })?;
    println!(
        "Native {} written: {} ({target}, value profile 3)",
        if assembly_only {
            "assembly"
        } else {
            "executable"
        },
        output.display()
    );
    Ok(())
}

// Checking performs parsing, graph validation, and emission without publishing
// an artifact or invoking the external assembler/linker. The native compiler
// rejects bad names itself, and it accepts calls to functions declared later,
// which fail in bytecode. Only warnings from the shared analysis apply here.

pub fn check(
    source: &Path,
    selected: Option<&str>,
    artifact: Option<&Path>,
) -> Outcome<Vec<Diagnostic>> {
    let target = selected.or(host_target()).ok_or_else(|| {
        error(
            source,
            "native host is unsupported; specify an explicit target",
        )
    })?;
    if !matches!(target, "x86_64-linux" | "x86_64-macos") {
        return Err(error(source, "unsupported native target"));
    }
    let assembly = crate::kelorin_compiler::native_assembly(source, target, artifact)?;
    println!(
        "Native check passed: {target}, value profile 3, {} assembly bytes",
        assembly.len()
    );
    let mut findings = check::check_file(source).unwrap_or_default();
    findings.retain(|item| !item.is_error());
    Ok(findings)
}
