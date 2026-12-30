//! ==========================================================================
//! KELORIN / Source navigation
//!
//! File     : compiler/rust/navigate.rs
//! Purpose  : Find what a name under the cursor refers to, across modules.
//! Contract : Works on open documents first, then on disk; reads modules only
//!            through paths the document itself imports.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

use crate::{
    lsp_wire::{path_to_uri, uri_to_path},
    outline::{Declaration, Outline, Role},
    program,
};
use std::{collections::HashMap, fs, path::PathBuf};

/// Open documents by identifier, with unsaved changes.
pub type Documents = HashMap<String, String>;

/// Source of an imported file and the identifier an editor opens it by.
pub struct Module {
    pub uri: String,
    pub source: String,
}

/// What the name under the cursor stands for.
pub enum Target<'a> {
    Local(&'a Declaration),
    Member {
        alias: &'a Declaration,
        name: &'a str,
    },
    Unbound(&'a str),
}

pub fn target<'a>(outline: &'a Outline, offset: usize) -> Option<Target<'a>> {
    let index = outline.name_at(offset)?;
    let name = outline.word(index);
    if index > 0 && outline.is_symbol(index - 1, b'.') {
        let alias = member_owner(outline, index - 1)?;
        return Some(Target::Member { alias, name });
    }
    let found = outline.resolve(name, outline.tokens[index].start);
    Some(found.map_or(Target::Unbound(name), Target::Local))
}

/// The module alias written before the `.` at a token index.
pub fn member_owner<'a>(outline: &'a Outline, dot: usize) -> Option<&'a Declaration> {
    let index = dot.checked_sub(1).filter(|i| outline.is_name(*i))?;
    // `a.b.c` reads a member of a value, which only exists while running.
    if index > 0 && outline.is_symbol(index - 1, b'.') {
        return None;
    }
    outline
        .resolve(outline.word(index), outline.tokens[index].start)
        .filter(|item| item.role == Role::Module)
}

/// Load the file behind a module alias, preferring an open document.
pub fn load(uri: &str, alias: &Declaration, documents: &Documents) -> Option<Module> {
    let relative = &alias.path;
    if !relative.ends_with(".kn") || relative.starts_with('/') || relative.contains(['\\', ':']) {
        return None;
    }
    let path = uri_to_path(uri)?.parent()?.join(relative);
    let path = fs::canonicalize(&path).unwrap_or(path);
    let open = documents
        .iter()
        .find(|(uri, _)| canonical(uri).as_deref() == Some(&path));
    if let Some((uri, source)) = open {
        return Some(Module {
            uri: uri.clone(),
            source: source.clone(),
        });
    }
    Some(Module {
        uri: path_to_uri(&path),
        source: program::read_source(&path).ok()?,
    })
}

pub fn canonical(uri: &str) -> Option<PathBuf> {
    let path = uri_to_path(uri)?;
    Some(fs::canonicalize(&path).unwrap_or(path))
}

/// The public declaration with a name, as seen by an importing file.
pub fn exported<'a>(outline: &'a Outline, name: &str) -> Option<&'a Declaration> {
    outline
        .declarations
        .iter()
        .find(|item| item.exported && item.name == name)
}
