# Developer Tooling

© Orbis Elite, Inc.

## Commands

| Command | Behavior |
| --- | --- |
| `kelorin lsp` | Language server: diagnostics, go-to-definition, references, document formatting |
| `kelorin format file.kn` | Brace-aware 4-space indent, LF endings, strip trailing spaces, final newline |
| `kelorin format file.kn --check` | Fail if formatting would change the file |
| `kelorin identity [--json]` | Canonical compiler / bytecode / native profile |
| `--diagnostic-format=json` | Machine-readable diagnostic object on stderr |

## Editor package

Install `Packages/Kelorin-Language.vsix` (0.6.7+). Commands:

- **Kelorin: Apply File Icons**
- **Kelorin: Recognize .kn Files**

Marketplace publish remains gated on `VSCE_PAT` / `OVSX_PAT` via
`integrations/editors/publish.sh`.

## Navigation scope

Definition and references are same-file identifier indexes suitable for editor
workflows. Cross-module semantic resolution remains available through the
selfhost analyzer and can be wired as a later LSP enrichment.

## Compatibility

Formatting changes layout only and must not change program meaning. See
[compatibility gates](compatibility-gates.md).
