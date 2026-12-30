# Language server settings to copy

© Orbis Elite, Inc.

Every editor starts the same server: `kelorin lsp` over standard input and
output. Choose the file whose outermost key your editor's documentation names
and merge it into your settings. `kelorin` must be on `PATH`; otherwise write
its absolute path.

| File | Outermost key | Goes into |
| --- | --- | --- |
| `language.toml` | `[[language]]` | The language file of tree-based terminal editors |
| `clients.json` | `clients` | Settings of the server client in package-based editors |
| `servers.json` | `servers` | Server settings of desktop editors |
| `languageserver.json` | `languageserver` | Server client plugins of modal editors |

Modal editors with a built-in client need none of these: see
`integrations/modal/lsp/`.
