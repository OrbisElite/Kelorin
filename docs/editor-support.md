# Editor support

© Orbis Elite, Inc.

## Install

Editors that install extension packages: choose
`Packages/Kelorin-Language.vsix` in the editor's "install from file" command.

Every other editor:

```sh
sh scripts/install-editor-support.sh --list      # what is found
sh scripts/install-editor-support.sh --dry-run   # what would change
sh scripts/install-editor-support.sh             # install or update
sh scripts/install-editor-support.sh --uninstall
```

The installer writes only Kelorin files, moves anything in their place to
`*.before-kelorin`, and never edits your configuration. It prints the lines you
have to add yourself. Language features need the `kelorin` program on `PATH`.

## What works, and how it was checked

"Run" means an actual editor or engine loaded the files. "Static" means only
their format was checked: **nobody has opened them in the editor yet.**

| Editor family | Target | Highlighting | Editing rules | Language server | Icon | Checked |
| --- | --- | --- | --- | --- | --- | --- |
| Extension packages | — | Yes | Yes | Yes, built in | Yes, on request | Grammar: run in a full engine. Client: run against a stand-in editor API with the real server. Inside an editor: **not checked** |
| Modal terminal editors | `modal` | Yes | Yes | With a client plugin | No | Run, version 9.0. Plugin settings: static |
| Modal editors with Lua | `modal-lua` | Yes | Yes | Yes, one line to add | No | Run, version 0.11.5, with the server |
| Lisp-based editors | `lisp` | Yes | Yes | Yes, built-in client | No | Static |
| Package-based editors | `package` | Yes | Yes | With a client package | No | Static |
| Bundle-based editors | `bundle` | Yes | Yes | No | No | Static |
| Tree-based terminal editors | `tree` | Yes | Yes | Yes, copied settings | No | Parser and queries: run on every `.kn` file here. In the editor: static |
| Desktop editors, XML rules | `desktop-xml` | Yes | Comments, folding | Copied settings | From the desktop | Static |
| Desktop editors, language specs | `desktop-lang` | Yes | Comments | No | From the desktop | Static |
| Code hosts | — | No | — | — | No | Needs a [registry entry](language-recognition.md) |

An editor that is not listed can use `integrations/grammars/` if it reads
`.tmLanguage` grammars, and `integrations/servers/` if it has a language client.

## Language server

`kelorin lsp` offers diagnostics, completion, hover text, call help, symbols,
definitions, references, and formatting. Imports are read from the open editor
first and from disk otherwise. See the
[protocol notes](../integrations/lsp/PROTOCOL.md).

Limits: one diagnostic at a time, because the compiler stops at the first
error; references cover the current document; no rename and no semantic colours.

## Trust

The extension package starts a program only in a workspace the user trusts. It
changes the icon theme or file associations only when asked. Other editors
follow their own rules.

## Tests

```sh
node tests/editor.cjs          # package contract, generated copies, snippets
node tests/editor-scopes.cjs   # highlighting
node tests/editor-client.cjs   # extension code
sh tests/lsp-features.sh       # language server
sh tests/editor-modal.sh       # modal editors that are installed
sh tests/editor-support.sh     # installer, in a temporary home
```

`make test` runs all of them and skips, with a message, what the machine lacks.
