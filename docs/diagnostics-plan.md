# Diagnostics Strengthening — Implementation Plan

© Orbis Elite, Inc.

Status: stable native codes shipped (`diagnostics.format_native`). Complements
[native-lifetime-plan.md](native-lifetime-plan.md).

## Current behavior

- VM / bytecode path: diagnostics usually include source path, line, and column
- Native runtime failures: `Kelorin native: <code>: <message>` plus optional
  `at module M, line L, column C`
- Shared code table in `compiler/selfhost/diagnostics.kn`

## Goals

1. One diagnostic shape across bootstrap VM and native executables:
   `path:line:column: code: message` (VM) and coded native messages (native)
2. Stable machine-readable codes for common failures (type, arity, overflow,
   bounds, import, capacity, assertion, division, call/execution limits)
3. Preserve non-zero exit status contracts already tested

## Delivered

1. Code table via `diagnostics.codes()` and `diagnostics.format_native(code, message)`
2. Statement sites through native expression evaluation failures
3. Negative acceptance tests require coded messages and site suffixes
4. Successful program output unchanged
5. Canonical build identity via `compiler/rust/identity.rs` and `kelorin identity [--json]`
6. Optional machine-readable failures: `--diagnostic-format=json`
7. Diagnostic spans (`end_line` / `end_column` / `code`) preserved from `.kn` reports
8. LSP JSON unescape + unique temp docs + stronger `tests/lsp.sh`

## Codes

| Code | Typical failures |
| --- | --- |
| `overflow` | checked integer arithmetic |
| `division` | division / remainder by zero |
| `assertion` | `assert(false)` |
| `call_limit` | call depth budget |
| `execution_limit` | step budget |
| `capacity` | arena / string / collection / argument limits |
| `bounds` | index, slice, empty pop, missing map key |
| `type` | incompatible value / result access / UTF-8 |
| `arity` | wrong call arity (compiler / future native) |
| `import` | module resolution |
| `native_profile` | unsupported native surface |

## Files

- `compiler/selfhost/diagnostics.kn`
- `compiler/selfhost/native_runtime.kn`, `native_data.kn`, `native_values.kn`,
  `native_maps.kn`, `native_files.kn`
- `tests/native-diagnostics.sh`

## Compatibility

Generation identity for successful builds must remain byte-identical. Diagnostic
text changes are allowed for failure paths with explicit test updates.
