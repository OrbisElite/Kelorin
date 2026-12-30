# Editor package publish status

© Orbis Elite, Inc.

| Item | Status |
| --- | --- |
| Local VSIX | Ready — `Packages/Kelorin-Language.vsix` (0.7.0) |
| Marketplace (`VSCE_PAT`) | Not published — token absent in this environment |
| Open VSX (`OVSX_PAT`) | Not published — token absent in this environment |
| Language registry entry | Not requested — public usage not measured (see `../registry/`) |

When tokens are available:

```sh
sh integrations/editors/build.sh "$PWD/Packages/Kelorin-Language.vsix"
sh integrations/editors/publish.sh
```

For the language registry, follow `integrations/registry/README.md`.
