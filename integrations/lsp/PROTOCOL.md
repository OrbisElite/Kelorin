# Language Server Interface

© Orbis Elite, Inc.

The planned Kelorin language server will implement the Language Server Protocol over standard input and output using JSON-RPC. A project-specific server is not required to open or edit `.kn` files; editor integrations may use the shared syntax grammar and language configuration independently.

## Planned capabilities

- Document synchronization and source-aware diagnostics
- Syntax highlighting tokens
- Completion for keywords, local names, functions, and built-in functions
- Go to definition and find references
- Document symbols and formatting
- Incremental analysis for open documents

## Compatibility rules

- The server identifier is `kelorin-lsp` and the language identifier is `kelorin`.
- Source files use the `.kn` extension and UTF-8 encoding.
- Diagnostics must use one-based source line and column positions at the editor boundary.
- The server must not require account access, telemetry, or network access for local language services.
- Semantic analysis must share the language specification and compiler analysis implementation.

## Implementation status

This document defines the interoperability target. A language server executable and editor marketplace packages have not yet been implemented or registered.
