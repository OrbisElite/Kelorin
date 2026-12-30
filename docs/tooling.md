# Developer Tooling

© Orbis Elite, Inc.

## Commands

| Command | Behavior |
| --- | --- |
| `kelorin lsp` | Language server: diagnostics, completion, hover, call help, symbols, navigation, formatting |
| `kelorin format file.kn` | Brace-aware 4-space indent, LF endings, strip trailing spaces, final newline |
| `kelorin format file.kn --check` | Fail if formatting would change the file |
| `kelorin identity [--json]` | Canonical compiler / bytecode / native profile |
| `--diagnostic-format=json` | Machine-readable diagnostic object on stderr |

## Editor package

Install `Packages/Kelorin-Language.vsix` (0.7.0). Commands:

- **Kelorin: Apply File Icons**
- **Kelorin: Recognize .kn Files**
- **Kelorin: Restart Language Server**

Other editors: see [editor support](editor-support.md).

Marketplace publish remains gated on `VSCE_PAT` / `OVSX_PAT` via
`integrations/editors/publish.sh`.

## Navigation scope

Definitions follow scopes and imports into other modules. References cover the
current document.

## Compatibility

Formatting changes layout only and must not change program meaning. See
[compatibility gates](compatibility-gates.md).
