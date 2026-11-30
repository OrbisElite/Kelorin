# Kelorin Language

© Orbis Elite, Inc.

Declarative editor support for independent, general-purpose Kelorin development.
No runtime extension code, external dependencies, network requests, or telemetry.

## Installation

Use the editor's **Extensions: Install from VSIX** command and select
`Kelorin-Language.vsix`. Open any `.kn` file and confirm the language mode is
**Kelorin**. The package supplies syntax coloring, bracket pairs, line comments,
snippets, and the approved Kelorin document icon.

The language icon works with compatible file icon themes. A selected theme can
override language icons. For an explicit mapping, select **Preferences: File Icon
Theme → Kelorin**. This optional theme maps `.kn` to the labeled document artwork
with the exterior Kelorin logo at the lower right, and uses neutral icons for
other files and folders. It replaces the selected file icon theme rather than
merging with it. No editor preference is changed automatically.

## Scope

The package targets the editor extension API declared in `package.json`.
It contains no debugger, language server, compiler installer, or formatter.
It is a local development package, not a published or marketplace-verified release.
The publisher field is a local package identity, not proof of account ownership.

## Document identity

`.kn` Explorer icons use the approved paper silhouette, readable **KELORIN**
label, and transparent exterior logo badge at the lower right. Source contents
are never altered. File-manager live thumbnails remain a separate desktop
surface; they keep the accepted portrait preview while the exterior live badge
is still under host acceptance.

## Verification

Package contents, contribution paths, language mapping, syntax declarations,
icon mappings, and archive integrity are checked. Interactive installation and
visual rendering require an actual compatible editor and remain pending.
