//! ==========================================================================
//! KELORIN / Build identity
//!
//! File     : compiler/rust/identity.rs
//! Purpose  : Single source of truth for compiler / bytecode / native profile.
//! Scope    : Independent, general-purpose Kelorin development.
//!
//! © Orbis Elite, Inc.
//! ==========================================================================

/// Public compiler version shown by `--version` and `kelorin identity`.
pub const COMPILER_VERSION: &str = "0.13.0";

/// Bytecode format number (format 4 → magic KELBC004).
pub const BYTECODE_FORMAT: u32 = 4;

/// On-disk bytecode magic for format 4.
pub const BYTECODE_MAGIC: &[u8; 8] = b"KELBC004";

/// Native value / emission profile.
pub const NATIVE_PROFILE: u32 = 3;

/// `kelorin.project` descriptor format.
pub const PROJECT_FORMAT: u32 = 1;

/// Human one-line identity for CLI `--version`.
pub fn version_line() -> String {
    format!(
        "Kelorin {COMPILER_VERSION} — host bootstrap — bytecode {BYTECODE_FORMAT}"
    )
}

/// Machine-readable identity JSON (single object, no trailing newline required).
pub fn identity_json() -> String {
    format!(
        "{{\"compiler\":\"{COMPILER_VERSION}\",\"bytecode_format\":{BYTECODE_FORMAT},\"bytecode_magic\":\"KELBC004\",\"native_profile\":{NATIVE_PROFILE},\"project_format\":{PROJECT_FORMAT}}}"
    )
}
