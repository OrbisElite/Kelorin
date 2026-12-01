# Kelorin Language Recognition

© Orbis Elite, Inc.

## Goal

Anyone opening a `.kn` file should see **Kelorin** — language mode, syntax
color, and the Kelorin document/logo identity — across editors, desktops, and
hosting services that accept language metadata.

## What Kelorin owns today

| Surface | Artifact | Behavior |
| --- | --- | --- |
| Editor package | `Packages/Kelorin-Language.vsix` (0.6.5+) | Language mode, grammar, icon themes, LSP client, badge |
| TextMate grammar (MIT) | `integrations/grammars/` + OrbisElite/kelorin-textmate | Shared highlighter for registries and hosts |
| Source attributes | `.gitattributes` | `linguist-language=Kelorin` when the host knows Kelorin |
| macOS Finder / Quick Look | `~/Applications/Kelorin.app` (`org.kelorin.source`) | Document ICNS + badge + thumbnail/preview extensions |
| Linux MIME | `integrations/freedesktop/` | `text/x-kelorin`, icon, thumbnailer |
| Windows shell | `integrations/win32/` | Register/unregister scripts + thumbnail provider sources |
| Linguist PR kit | `integrations/grammars/linguist/` | Fragment, template, usage-gate helper |

## Local acceptance (must pass before claiming icons)

| Host | Check |
| --- | --- |
| Cursor / compatible editor | `.kn` language mode = Kelorin; File Icon Theme = Kelorin or Kelorin Explorer; orange glyph or `K` badge visible |
| macOS Finder | `mdls` reports `org.kelorin.source`; large icons show document artwork + exterior logo badge |
| Grammar package | `integrations/grammars/kelorin.tmLanguage.json` loads in a TextMate-class host |

Commands:

```sh
# Editor package
sh integrations/editors/build.sh "$PWD/Packages/Kelorin-Language.vsix"
# then: Extensions → Install from VSIX → Kelorin: Apply File Icons

# macOS desktop
sh integrations/cocoa/doctor.sh
sh integrations/cocoa/setup.sh   # or build.sh + install.sh
sh integrations/cocoa/verify.sh
mdls -name kMDItemContentType examples/functions.kn
```

## Hosting-service language badge (GitHub Linguist)

Public language bars are an **external registry** decision. Kelorin prepares:

1. MIT grammar at [OrbisElite/kelorin-textmate](https://github.com/OrbisElite/kelorin-textmate)
2. Real samples under `integrations/grammars/samples/`
3. Proposed entry: `integrations/grammars/linguist/languages.yml.fragment`
4. Draft PR body: `integrations/grammars/linguist/PR_TEMPLATE.md`

### Usage gate (hard)

Upstream rejects new languages without sufficient public usage. Measure with:

```sh
sh integrations/grammars/linguist/check-usage.sh
```

Gate: **≥ 2000** non-fork code results for `extension:kn -fork:true`, with a
reasonable spread across repositories. **Do not open a Linguist PR until this
gate is met.** Opening early wastes review and gets closed.

After merge and platform deploy, `.kn` files gain the Kelorin label and
grammar-based highlighting on that host.

## Editor marketplace

```sh
sh integrations/editors/build.sh "$PWD/Packages/Kelorin-Language.vsix"
# Requires VSCE_PAT and/or OVSX_PAT:
sh integrations/editors/publish.sh
```

Without tokens, the VSIX remains the installable artifact. Publisher id in
package metadata is `orbis-elite` (interop identity, not a live listing proof).

## Editor and tool matrix

| Tool family | Path |
| --- | --- |
| Compatible editor (VSIX) | Install `Packages/Kelorin-Language.vsix`; **Kelorin: Apply File Icons** |
| TextMate | Open `integrations/grammars/kelorin.tmLanguage.json` as a bundle grammar |
| Sublime Text | Package with `integrations/grammars/sublime/Kelorin.sublime-syntax` shim or load the TextMate JSON via a ConvertToUTF8-compatible workflow; prefer the JSON grammar as source of truth |
| Desktop file managers | `LANGUAGE_SUPPORT.md` + `integrations/cocoa|freedesktop|win32` |
| Language servers | `kelorin lsp` + VSIX client; `integrations/lsp/PROTOCOL.md` |

No single archive can force every product worldwide to recognize a new language.
Kelorin ships grammar, icons, and adapters; each host adopts them through its
own channel.

## Commit identity

All Kelorin commits use this exact author and committer name:

```text
Yudhi Isman and Orbis Elite <orbiselite+commits@gmail.com>
```

The display name must remain exactly `Yudhi Isman and Orbis Elite`. Local hooks
in `.githooks/` strip foreign `Co-authored-by` trailers. Enable with
`git config core.hooksPath .githooks` in a clone.
