# Kelorin Language

© Orbis Elite, Inc.

Editor support for Kelorin: syntax highlighting, icons, snippets, and optional
`kelorin lsp` diagnostics. No telemetry.

## Installation

1. Build or download the CLI (`make engine` → `build/kelorin`).
2. Command Palette → **Extensions: Install from VSIX**
3. Select `Packages/Kelorin-Language.vsix` (version **0.6.5**+)
4. Open any `.kn` file and confirm the language mode is **Kelorin**

For icons, either:

- Command Palette → **Kelorin: Apply File Icons**, or
- Preferences → **File Icon Theme** → **Kelorin** (compact) / **Kelorin Explorer** (full set)

## Syntax colors

The TextMate grammar maps:

| Construct | Scope family (theme-dependent color) |
| --- | --- |
| `fn` / `let` / `var` | storage.type |
| `if` / `while` / `return` | keyword.control |
| Strings | string.quoted |
| Numbers / `true` / `false` | constant |
| Builtins (47) | support.function.builtin |
| Calls / definitions | entity.name.function |
| Comments | comment.line |

If text is still plain white, the file is almost certainly **Plain Text** — run
**Kelorin: Recognize .kn Files** or reinstall the VSIX.

## Language server

Settings:

- `kelorin.executable` — path to the `kelorin` binary (default `kelorin`)
- `kelorin.lsp.enabled` — start `kelorin lsp` (default `true`)
- `kelorin.iconTheme` — `kelorin` or `kelorin-explorer`

## Scope

Local development package. Publisher field is package identity, not marketplace
proof. Grammar sources also live in `integrations/grammars/` and
[OrbisElite/kelorin-textmate](https://github.com/OrbisElite/kelorin-textmate).
