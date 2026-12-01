# Kelorin TextMate Grammar

© Orbis Elite, Inc.

MIT-licensed TextMate grammar for **Kelorin** source files (`.kn`).
This package is an interoperability material for editors, highlighters, and
language-detection registries. It does not grant rights to the Kelorin compiler
or runtime beyond the project LICENSE.

## Identity

| Field | Value |
| --- | --- |
| Language | Kelorin |
| Extension | `.kn` |
| Scope | `source.kelorin` |
| Color | `#FF4D00` (Kelorin Ember) |

## Use

- Editor package: prefer `Packages/Kelorin-Language.vsix` for full language + icon support.
- Standalone grammar: `kelorin.tmLanguage.json` for TextMate-compatible hosts.
- Linguist samples: `samples/` (real Kelorin compiler and library modules).

## Linguist entry (proposed)

Canonical fragment and PR kit:

- `linguist/languages.yml.fragment`
- `linguist/PR_TEMPLATE.md`
- `linguist/check-usage.sh` (usage gate helper)

```yaml
Kelorin:
  type: programming
  color: "#FF4D00"
  extensions:
    - ".kn"
  tm_scope: source.kelorin
  ace_mode: text
  aliases:
    - kn
    - kelorin
```

Recognition on hosting platforms requires their language registry to accept
Kelorin **after** the public usage gate is met (see
`docs/github-language-recognition.md`). Until then, install the Kelorin editor
package for local highlighting and document icons.

## Sublime Text

See `sublime/README.md`.
