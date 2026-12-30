# File Identity and Icon Support

© Orbis Elite, Inc.

The source extension is `.kn`; its visible language label is KELORIN. Approved
symbol geometry and transparent exports are maintained in the identity assets.
Source contents remain controlled by the developer. Icon integration must never
insert branding into a user's source text.

## Current evidence

| Surface | Implementation | Verification |
| --- | --- | --- |
| Native desktop document artwork | Transparent exterior symbol in the static document icon | `integrations/resources/kelorin-document.*` present |
| Native live source thumbnail | Portrait source excerpt and KELORIN label | Cocoa thumbnail/preview extensions shipped in Kelorin.app |
| Exterior symbol with live thumbnail | Badge from `KelorinBadge.icns` at the lower-right overhang | Bundle resources verified; Finder visual acceptance on host |
| Editor package 0.7.0 | `.kn` → Kelorin language + Kelorin / Kelorin Explorer icon themes | Install the package, then apply via **Kelorin: Apply File Icons** |
| macOS UTI | `org.kelorin.source` via `~/Applications/Kelorin.app` | `mdls` reports type on sample `.kn` |
| Additional desktop adapters | Linux MIME + Windows shell sources | Install/register scripts present; host visual acceptance per OS |

## Distribution requirements

A file extension by itself cannot install a viewer, an editor theme, or system
integration. Each supported host needs its own accepted registration mechanism.
An installed editor theme may control icons independently of the operating system.
Public registries and marketplaces require separate submissions where applicable.

Preserve the accepted live preview composition while verifying exterior badging
on each host. A static document icon is not proof that a live thumbnail displays
the same symbol. Do not install a background watcher or assign persistent
per-file custom icons as an unannounced substitute for file-type integration.

## Acceptance criteria

For each supported host, test a newly created `.kn` file, an existing file,
source changes, multiple folders, supported icon sizes, light and dark surfaces,
application upgrades, and removal. Record the exact host version and active
editor theme. Claim support only for the tested combination and behavior.
