# Recognition Verification Checklist

© Orbis Elite, Inc.

Use this table after installing adapters. Record host version and theme. Claim
support only for rows you personally verified.

| Host | Version | Highlight | Language label | File icon / badge | Notes |
| --- | --- | --- | --- | --- | --- |
| Editor with the extension package | | | Kelorin | Kelorin theme / K badge | |
| macOS Finder | | n/a | org.kelorin.source | Document + exterior badge | |
| macOS Quick Look | | n/a | | Thumbnail / preview | |
| Linux file manager + MIME | | n/a | text/x-kelorin | MIME icon | |
| Windows Explorer | | n/a | | Shell icon / thumbnail | |
| Code host (after the registry entry) | | | Kelorin | language bar color `#FF4D00` | Only after merge |
| Each target of `scripts/install-editor-support.sh` | | | Kelorin | | See [editor support](editor-support.md) |

## Quick probes

```sh
# macOS type
mdls -name kMDItemContentType examples/hello.kn

# Registry usage requirement
sh integrations/registry/check-usage.sh

# Editor package present
ls -l Packages/Kelorin-Language.vsix
```
