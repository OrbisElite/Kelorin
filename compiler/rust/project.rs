//! ==========================================================================
//! KELORIN / Project
//!
//! File     : compiler/rust/project.rs
//! Purpose  : Create protected project files and validate format-1
//!            descriptors.
//! Scope    : Independent, general-purpose Kelorin development.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::program::*;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};
pub fn init(directory: &str) -> Outcome<()> {
    let error = |m| Diagnostic::new(directory, 1, 1, m);
    if directory.is_empty() || directory.len() > TEXT_LIMIT {
        return Err(error("invalid project directory".into()));
    }
    fs::create_dir(directory).map_err(|e| {
        error(format!(
            "cannot create project directory: {e}; existing contents preserved"
        ))
    })?;
    let files = [
        ("kelorin.project", include_str!("templates/kelorin.project")),
        ("main.kn", include_str!("templates/main.kn")),
        ("tests.kn", include_str!("templates/tests.kn")),
    ];
    for (name, contents) in files {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(Path::new(directory).join(name))
            .map_err(|_| {
                error(format!(
                    "cannot create project file '{name}'; partial project may remain"
                ))
            })?;
        f.write_all(contents.as_bytes())
            .and_then(|_| f.flush())
            .map_err(|_| {
                error(format!(
                    "cannot complete project file '{name}'; partial project may remain"
                ))
            })?;
    }
    println!("Created Kelorin project.");
    Ok(())
}
fn relative_source(path: &str) -> bool {
    path.len() >= 4
        && path.len() <= 1024
        && path.ends_with(".kn")
        && !path
            .bytes()
            .any(|b| b < 32 || b == 127 || b == b'\\' || b == b':')
        && path
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != "..")
}
pub fn open(directory: &str) -> Outcome<(String, String)> {
    std::env::set_current_dir(directory).map_err(|e| {
        Diagnostic::new(
            directory,
            1,
            1,
            format!("cannot enter project directory: {e}"),
        )
    })?;
    let source = read_source(Path::new("kelorin.project"))?;
    parse(&source)
}
fn parse(source: &str) -> Outcome<(String, String)> {
    let error = |line, m| Diagnostic::new("kelorin.project", line, 1, m);
    if source.len() > 4096 {
        return Err(error(1, "project descriptor exceeds 4096 bytes".into()));
    }
    let mut format = false;
    let mut entry = None;
    let mut test = None;
    let trim = |s: &str| s.trim_matches([' ', '\t', '\r']).to_string();
    for (i, row) in source.split('\n').enumerate() {
        let row = trim(row);
        if row.is_empty() || row.starts_with('#') {
            continue;
        }
        let (key, value) = row.split_once('=').ok_or_else(|| {
            error(
                i as u32 + 1,
                "expected key = value in project descriptor".into(),
            )
        })?;
        let key = trim(key);
        let value = trim(value);
        match key.as_str() {
            "format" => {
                if format {
                    return Err(error(i as u32 + 1, "duplicate project format".into()));
                }
                if value != "1" {
                    return Err(error(i as u32 + 1, "unsupported project format".into()));
                }
                format = true;
            }
            "entry" | "test" => {
                let slot = if key == "entry" {
                    &mut entry
                } else {
                    &mut test
                };
                if slot.is_some() {
                    return Err(error(i as u32 + 1, "duplicate project field".into()));
                }
                if !relative_source(&value) {
                    return Err(error(
                        i as u32 + 1,
                        "project source path must be relative .kn without dot segments".into(),
                    ));
                }
                *slot = Some(value);
            }
            _ => {
                return Err(error(
                    i as u32 + 1,
                    format!("unknown project field '{key}'"),
                ))
            }
        }
    }
    match (format, entry, test) {
        (true, Some(e), Some(t)) => Ok((e, t)),
        _ => Err(error(
            1,
            "project requires format, entry, and test fields".into(),
        )),
    }
}
