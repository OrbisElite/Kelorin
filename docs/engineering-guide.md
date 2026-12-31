# Kelorin Engineering Guide

© Orbis Elite, Inc.

Kelorin is an independent, general-purpose programming language for developers
and organizations worldwide. Its implementation must not depend on an internal
product identity or require an organization-specific application.

## File documentation

Use a concise English header for maintained implementation files. Identify the
component, its purpose, and a meaningful maintenance constraint. Use the form
below with the language's valid comment syntax:

```c
/*
 * KELORIN | Component name
 *
 * Purpose
 *   Describe the responsibility of this file.
 *
 * Maintenance
 *   Explain the constraint a future change must preserve.
 *
 * © Orbis Elite, Inc.
 */
```

Comments should explain ownership, invariants, error behavior, compatibility,
and non-obvious decisions. Do not narrate every statement or promise capabilities
that the implementation does not provide. Keep decorative framing compact.

Do not insert comments into strict JSON, binary resources, checksums, or other
formats that reject them. Describe those files in adjacent documentation or an
inventory. Generated assets should identify their source in metadata rather
than receiving manual edits that are lost on regeneration. LICENSE and NOTICE
retain their extensionless names, and the license texts in `LICENSE-MIT` and
`LICENSE-APACHE` are never edited.

## Component map

| Location | Responsibility |
| --- | --- |
| `compiler/rust/main.rs` | Active command dispatch and process lifecycle |
| `compiler/rust/execute.rs` | Bytecode decoding and the VM dispatch loop |
| `compiler/rust/scopes.rs` | Static scope layout used to resolve variables |
| `compiler/rust/frontend.rs` | Source tokens, module graph, and instruction generation |
| `compiler/rust/program.rs` | Diagnostics, source loading, budgets, and bytecode persistence |
| `compiler/rust/runtime.rs` | Values, scopes, builtin calls, and module loading |
| `compiler/rust/project.rs` | Offline project initialization and descriptor validation |
| `compiler/rust/io.rs` | Results, bytes, and bounded file transfers |
| `compiler/rust/tasks.rs` | Tasks, deadlines, and waiting operations |
| `compiler/rust/host_wait.rs` | Host calls for waiting; contains unsafe code |
| `compiler/rust/tls.rs` | TLS functions, their states, and their error codes |
| `compiler/rust/host_tls.rs` | Host calls for TLS; contains unsafe code |
| `compiler/rust/data.rs` | Collections and Unicode text operations |
| `compiler/selfhost/` | Independently tested compiler foundation written in `.kn` |
| `bootstrap/` | Optional C compatibility reference |
| `library/` | Reusable algorithms implemented in `.kn` |
| `preview/` | Portable source preview exports |
| `integrations/cocoa/` | Native viewer, thumbnails, and desktop installation |
| `integrations/editors/` | Declarative language and icon theme package |
| `integrations/resources/` | Document artwork used by desktop adapters |
| `Assets/` | Visual identity masters, exports, and gallery |
| `tests/` | Behavioral checks and simulated installation workflows |
| `docs/` | Usage, compatibility, evidence, and development guidance |

## Naming and maintenance

Name files for their responsibility. Avoid temporary milestone names, duplicated
version suffixes, and promotional adjectives. Preserve established paths when
renaming would break imports, installation, or documentation. Use release
metadata for versions. Record historical progress in documentation.

Before changing a component, read its implementation and related contracts.
After changing behavior, verify meaningful success and failure cases. Distinguish
portable tests, simulated platform tests, and actual device results. A simulated
installer test does not establish native signing or visible desktop behavior.

Rust implementation files use module documentation comments and standard
formatting. Check with `rustfmt --edition 2021 --check compiler/rust/*.rs`.
The build denies warnings. Never label reference checks as proof of universal
equivalence or claim native application support from a bytecode test.
