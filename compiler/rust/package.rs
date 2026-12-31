//! ==========================================================================
//! KELORIN / Offline package client
//!
//! File     : compiler/rust/package.rs
//! Purpose  : Verify a project lock and restore pinned files from a local mirror.
//! Contract : No network. Mirror bytes must match the lock digest before publish.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::program::{Diagnostic, Outcome};
use crate::{project, sha256};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

fn error(message: impl Into<String>) -> Diagnostic {
    Diagnostic::new("kelorin.lock", 1, 1, message)
}

pub fn verify(directory: &str) -> Outcome<()> {
    let count = project::verify_lock(directory)?;
    println!("Verified {count} packages.");
    Ok(())
}

/// Restore missing or mismatched lock files from a local mirror tree.
/// The mirror uses the same relative paths named in `kelorin.lock`.
pub fn install(directory: &str, mirror: &str) -> Outcome<()> {
    if mirror.is_empty() {
        return Err(error("package mirror path is empty"));
    }
    let packages = project::locked_packages(directory)?;
    let mirror_root = Path::new(mirror);
    if !mirror_root.is_dir() {
        return Err(error(format!("package mirror '{mirror}' is not a directory")));
    }
    let mut restored = 0usize;
    let mut kept = 0usize;
    for package in &packages {
        let destination = Path::new(directory).join(&package.path);
        if file_matches(&destination, &package.digest)? {
            kept += 1;
            continue;
        }
        let source = mirror_file(mirror_root, &package.path)?;
        let bytes = fs::read(&source).map_err(|e| {
            error(format!(
                "package mirror cannot read '{}': {e}",
                package.path
            ))
        })?;
        let actual = format!("sha256-{}", sha256::digest_hex(&bytes));
        if actual != package.digest {
            return Err(error(format!(
                "package mirror digest mismatch for '{}'",
                package.path
            )));
        }
        publish(&destination, &bytes)?;
        restored += 1;
    }
    project::verify_lock(directory)?;
    println!("Installed packages: restored {restored}, already present {kept}.");
    Ok(())
}

fn file_matches(path: &Path, digest: &str) -> Outcome<bool> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => {
            return Err(error(format!(
                "cannot inspect package '{}': {e}",
                path.display()
            )))
        }
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(error(format!(
            "package path '{}' must be a regular file",
            path.display()
        )));
    }
    let bytes = fs::read(path).map_err(|e| {
        error(format!(
            "cannot read package '{}': {e}",
            path.display()
        ))
    })?;
    Ok(format!("sha256-{}", sha256::digest_hex(&bytes)) == digest)
}

fn mirror_file(mirror: &Path, relative: &str) -> Outcome<PathBuf> {
    let joined = mirror.join(relative);
    let metadata = fs::symlink_metadata(&joined).map_err(|e| {
        error(format!(
            "package mirror is missing '{relative}': {e}"
        ))
    })?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(error(format!(
            "package mirror path '{relative}' must be a regular file"
        )));
    }
    let mirror_real = fs::canonicalize(mirror)
        .map_err(|e| error(format!("cannot resolve package mirror: {e}")))?;
    let file_real = fs::canonicalize(&joined)
        .map_err(|e| error(format!("cannot resolve package mirror path '{relative}': {e}")))?;
    if !file_real.starts_with(&mirror_real) {
        return Err(error(format!(
            "package mirror path '{relative}' leaves the mirror"
        )));
    }
    Ok(file_real)
}

fn publish(destination: &Path, bytes: &[u8]) -> Outcome<()> {
    if let Some(parent) = destination.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent).map_err(|e| {
                error(format!(
                    "cannot create package directory '{}': {e}",
                    parent.display()
                ))
            })?;
        }
    }
    if fs::symlink_metadata(destination).is_ok() {
        let metadata = fs::symlink_metadata(destination).map_err(|e| {
            error(format!(
                "cannot inspect package '{}': {e}",
                destination.display()
            ))
        })?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(error(format!(
                "refusing to replace package path '{}'",
                destination.display()
            )));
        }
    }
    let file_name = destination
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| error("package path has no file name"))?;
    let temporary = destination.with_file_name(format!(".{file_name}.kelorin-tmp"));
    if fs::symlink_metadata(&temporary).is_ok() {
        return Err(error(format!(
            "temporary package path '{}' already exists",
            temporary.display()
        )));
    }
    let write = (|| -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temporary, destination)?;
        Ok(())
    })();
    if let Err(e) = write {
        let _ = fs::remove_file(&temporary);
        return Err(error(format!(
            "cannot publish package '{}': {e}",
            destination.display()
        )));
    }
    Ok(())
}
