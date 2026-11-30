# Kelorin Language Recognition

© Orbis Elite, Inc.

## Goal

Anyone opening a `.kn` file should see **Kelorin** — not a generic text blob —
in hosting services, editors, and developer tools that support language
metadata and icons.

## What Kelorin owns today

| Surface | Artifact | Behavior |
| --- | --- | --- |
| Editor highlighting + icons | `Packages/Kelorin-Language.vsix` | Keywords, strings, numbers, builtins, document logo |
| TextMate grammar (MIT) | `integrations/grammars/` | Shared grammar for registries and hosts |
| Source attributes | `.gitattributes` | Declares `*.kn` as Kelorin when the host knows the language |
| Desktop identity | `integrations/resources/kelorin-document.*` | Paper + exterior logo badge |

Install the VSIX locally to get colorful `.kn` highlighting and Kelorin icons
immediately. Hosting-site language badges and colored diffs appear only after
that host’s language registry accepts Kelorin.

## Hosting-service language badge

Public language detection (the colored language name beside a repository) is an
external registry decision. Kelorin prepares:

1. MIT grammar package under `integrations/grammars/`
2. Real samples under `integrations/grammars/samples/`
3. Proposed `languages.yml` fields in `integrations/grammars/README.md`
4. This acceptance record

The Kelorin language repository is public. The MIT grammar package is published
at [OrbisElite/kelorin-textmate](https://github.com/OrbisElite/kelorin-textmate)
for registry `add-grammar` and editor reuse.

Grow public `.kn` usage across repositories, then open a language-registry pull
request with search evidence, the grammar URL, and samples. After merge and
platform deployment, `.kn` files gain the Kelorin label and grammar-based
highlighting on that host.

## Editor and tool matrix

| Tool family | Path |
| --- | --- |
| Compatible editor (VSIX) | Install `Packages/Kelorin-Language.vsix`; select Kelorin file icon theme |
| TextMate / Sublime-class | Load `integrations/grammars/kelorin.tmLanguage.json` |
| Desktop file managers | Install adapters under `integrations/` per `LANGUAGE_SUPPORT.md` |
| Language servers | Protocol notes in `integrations/lsp/`; executable server remains future work |

No single archive can force every product worldwide to recognize a new language.
Kelorin ships the canonical grammar, icons, and adapters; each host must adopt
them through its own registration channel.

## Commit identity

All Kelorin commits use this exact author and committer name:

```text
Yudhi Isman and Orbis Elite <orbiselite+commits@gmail.com>
```

The display name must remain exactly `Yudhi Isman and Orbis Elite`. The
`+commits` Gmail address delivers to the same Orbis Elite inbox while staying
unlinked from the GitHub username chip, so GitHub renders that full name instead
of `orbis-elite`. Do not substitute another product name, username, or
`Co-authored-by` trailer.

Local hooks in `.githooks/` strip and reject foreign `Co-authored-by` trailers
so Kelorin history never attributes work to another product. Enable with
`git config core.hooksPath .githooks` in a clone.
