# Source Notes and Documentation Comments

© Orbis Elite, Inc.

## Project convention

Maintain a clear English file header in every maintained source file touched by a
work package. Use the language's valid comment delimiter and preserve executable
shebangs, compiler attributes, encoding requirements, and format rules. JSON and
other formats without comments must remain valid; describe them in adjacent
Markdown or an existing schema-supported metadata field instead.

Headers identify the Kelorin component, the actual file, its purpose, and meaningful
contracts or limits. Keep separator widths consistent and attribution exactly
`© Orbis Elite, Inc.`. Do not insert phase labels, promotional claims, unrelated
product names, unsupported certification claims, or a copied example's prose.

```kn
// ==========================================================================
// KELORIN / Source analysis
//
// File     : compiler/selfhost/parser.kn
// Purpose  : Retain source structure for later compiler analysis.
// Contract : Input is inspected as data and is never executed.
//
// © Orbis Elite, Inc.
// ==========================================================================
```

The example illustrates the convention; each real file describes its actual role.
For generated project templates, show the generated filename rather than an
internal template path. Retain the approved full logo above README content.

## Comments inside code

Explain why a boundary exists, what inputs/outputs mean, ownership and lifetime,
mutation, side effects, units, source-coordinate conventions, failure propagation,
recovery, and non-obvious invariants. Put a short contract above a
public entry point, separated from code by one blank line and focused comments beside the relevant logic. Use source
language documentation-comment syntax where supported; ordinary `.kn` line comments
are appropriate until a documentation extractor is implemented.

Do not repeat obvious assignments, cover every line with a heading, or replace
clear names with prose. A comment must stay accurate when behavior changes. Changes
to limits or compatibility require the comment, public documentation, and tests to
change together. User-created `.kn` programs do not require these project headers.

## Spacing

Leave one blank line after the complete file header, after a standalone comment
group before its code, and between logical function definitions. Keep multiline
comment text together. Use four-space indentation in `.kn` sources and avoid
trailing whitespace. Preserve mandatory shebang and format positions. Do not
insert comments into formats that cannot represent them.

The semantic components follow this rule, and the maintained `.kn` compiler,
library, and example sources have been normalized at comment-to-code boundaries.
A short inline comment may stay beside the expression it explains; do not add
empty lines inside literals or break syntax to satisfy a visual preference.

## Scope of this delivery

The 0.5.0 work applies structured headers to the active compiler, Kelorin libraries,
examples, tests, and principal build/project descriptors. The preserved bootstrap
reference, approved brand collection, legal terms, platform integration, and
packaged editor artifacts retain their existing provenance and documentation.
Future changes to those components must follow this convention where their file
formats permit comments. No unsupported block-comment syntax is introduced into
Kelorin source.

The 0.7.0 IR modules, execution adapter, example, and acceptance scripts follow
the same header and blank-line convention. Operation rules and resource limits
are explained where maintained, with the public contract in
[intermediate representation](intermediate-representation.md).


The 0.8.0 backend, host boundary, and tests retain purpose headers, attribution,
and blank lines after standalone comments. Comments explain ownership, identity,
validation, and resource invariants rather than restating individual statements.
