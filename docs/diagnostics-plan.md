# Diagnostics Strengthening — Implementation Plan

© Orbis Elite, Inc.

Status: first delivery landed (statement sites on native failures). Complements
[native-lifetime-plan.md](native-lifetime-plan.md).

## Current behavior

- VM / bytecode path: diagnostics usually include source path, line, and column
- Native runtime failures: often message + exit status only (no source location)
- Compiler generation / selfhost: first failure reported; structured CLI codes incomplete

## Goals

1. One diagnostic shape across bootstrap VM and native executables:
   `path:line:column: code: message`
2. Stable machine-readable codes for common failures (type, arity, overflow,
   bounds, import, capacity)
3. Preserve non-zero exit status contracts already tested

## First delivery

1. Define a small code table in documentation and `.kn` native support modules
2. Propagate span/module index through native expression evaluation failures
3. Extend negative acceptance tests to require `:`-delimited locations
4. Do not change successful program output

## Files (expected)

- `compiler/selfhost/diagnostics.kn` (shared codes / formatting helpers)
- `compiler/selfhost/native_runtime.kn` / `native_support.kn`
- `compiler/rust/native.rs` (host printing bridge if required)
- `tests/native.sh`, `tests/native-values.sh`, new diagnostics assertions

## Compatibility

Generation identity for successful builds must remain byte-identical. Diagnostic
text changes are allowed for failure paths with explicit test updates.
