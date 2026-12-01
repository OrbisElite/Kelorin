# Editor package publish status

© Orbis Elite, Inc.

| Item | Status |
| --- | --- |
| Local VSIX | Ready — `Packages/Kelorin-Language.vsix` (0.6.5+) |
| Marketplace (`VSCE_PAT`) | Not published — token absent in this environment |
| Open VSX (`OVSX_PAT`) | Not published — token absent in this environment |
| Linguist upstream PR | Not opened — usage gate not verified (see `../grammars/linguist/`) |

When tokens are available:

```sh
sh integrations/editors/build.sh "$PWD/Packages/Kelorin-Language.vsix"
sh integrations/editors/publish.sh
```

When the Linguist gate is met:

```sh
sh integrations/grammars/linguist/check-usage.sh
# then open PR using linguist/PR_TEMPLATE.md
```
