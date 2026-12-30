# Kelorin Language Recognition

© Orbis Elite, Inc.

## Goal

Anyone opening a `.kn` file should see **Kelorin** — language mode, syntax
color, and the Kelorin document/logo identity — across editors, desktops, and
hosting services that accept language metadata.

## What Kelorin owns today

| Surface | Artifact | Behavior |
| --- | --- | --- |
| Editor package | `Packages/Kelorin-Language.vsix` (0.7.0) | Language mode, grammar, icon themes, LSP client, badge |
| Grammar (MIT) | `integrations/grammars/` and its public copy | Shared highlighter for registries and hosts |
| Source attributes | `.gitattributes` | `linguist-language=Kelorin` when the host knows Kelorin |
| macOS Finder / Quick Look | `~/Applications/Kelorin.app` (`org.kelorin.source`) | Document ICNS + badge + thumbnail/preview extensions |
| Linux MIME | `integrations/freedesktop/` | `text/x-kelorin`, icon, thumbnailer |
| Windows shell | `integrations/win32/` | Register/unregister scripts + thumbnail provider sources |
| Registry kit | `integrations/registry/` | Entry, samples, justification, usage search |

## Local acceptance (must pass before claiming icons)

| Host | Check |
| --- | --- |
| Editor with the extension package | `.kn` language mode = Kelorin; File Icon Theme = Kelorin or Kelorin Explorer; orange glyph or `K` badge visible |
| macOS Finder | `mdls` reports `org.kelorin.source`; large icons show document artwork + exterior logo badge |
| Grammar package | `integrations/grammars/kelorin.tmLanguage.json` passes `tests/editor-scopes.cjs` |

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

## Language label on code hosts

Code hosts take language names, colours, and highlighting from a public
registry. Kelorin is **not listed there yet**, so hosts show `.kn` files as plain
text, and `.gitattributes` cannot change that. The registry itself
lists no other language for `.kn`.

The registry requires at least 2000 public files in the last year, forks
excluded, spread over many owners. A search on 2026-12-31 found
no public Kelorin use outside the project, and other languages also use `.kn`. The
complete kit, the evidence, and the steps are in
[`integrations/registry/`](../integrations/registry/README.md). A request made
before the requirement is met is closed.

## Editors

See [editor support](editor-support.md) for the installer, the extension
package, and a table of what was tested. Publishing the package needs the
owner's access tokens; see `integrations/editors/PUBLISH_STATUS.md`.

No single archive can make every product recognize a new language. Kelorin ships
grammars, icons, and adapters; each host adopts them through its own channel.

## Commit identity

All Kelorin commits use this exact author and committer name:

```text
Yudhi Isman and Orbis Elite <orbiselite+commits@gmail.com>
```

The display name must remain exactly `Yudhi Isman and Orbis Elite`. Local hooks
in `.githooks/` strip foreign `Co-authored-by` trailers. Enable with
`git config core.hooksPath .githooks` in a clone.
