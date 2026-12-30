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
- `textDocument/didOpen`, `didChange`, `didSave`, `didClose`
- `textDocument/publishDiagnostics` from the shared frontend compiler; imports
  use the unsaved text of open documents
- `textDocument/completion`, `hover`, `signatureHelp`, `documentSymbol`,
  `definition`, `references` (current document), and `formatting`

A request before `initialize` or after `shutdown` receives an error. Damaged
messages are reported and do not end the session. Positions count UTF-16 units.

## Planned capabilities

- Semantic tokens, rename, and references across modules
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

The server is available via `kelorin lsp`. See `tests/lsp.sh`,
`tests/navigate.sh`, and `tests/lsp-features.sh`.
