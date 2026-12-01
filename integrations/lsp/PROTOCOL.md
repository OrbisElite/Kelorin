# Language Server Interface

© Orbis Elite, Inc.

The Kelorin language server implements a minimal Language Server Protocol subset
over standard input and output using JSON-RPC. Start it with:

```sh
./build/kelorin lsp
```

A project-specific server is not required to open or edit `.kn` files; editor
integrations may use the shared syntax grammar and language configuration
independently.

## Delivered capabilities

- `initialize` / `initialized` / `shutdown` / `exit`
- Full-document synchronization (`textDocumentSync = 1`)
- `textDocument/didOpen`, `didChange`, `didClose`
- `textDocument/publishDiagnostics` from the shared frontend compiler

## Planned capabilities

- Semantic tokens and completion
- Go to definition and find references
- Document symbols and formatting
- Incremental analysis for open documents

## Compatibility rules

- The server identifier is `kelorin-lsp` and the language identifier is `kelorin`.
- Source files use the `.kn` extension and UTF-8 encoding.
- Diagnostics must use one-based source line and column positions at the editor
  boundary (LSP transports zero-based positions).
- The server must not require account access, telemetry, or network access for
  local language services.
- Semantic analysis must share the language specification and compiler analysis
  implementation.

## Implementation status

Minimal diagnostics server is available via `kelorin lsp`. Marketplace packaging
and richer navigation features remain future work. See `tests/lsp.sh`.
