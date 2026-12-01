# Recognition Verification Checklist

© Orbis Elite, Inc.

Use this table after installing adapters. Record host version and theme. Claim
support only for rows you personally verified.

| Host | Version | Highlight | Language label | File icon / badge | Notes |
| --- | --- | --- | --- | --- | --- |
| Cursor | | | Kelorin | Kelorin theme / K badge | |
| Compatible editor + VSIX | | | Kelorin | Kelorin theme | |
| macOS Finder | | n/a | org.kelorin.source | Document + exterior badge | |
| macOS Quick Look | | n/a | | Thumbnail / preview | |
| Linux file manager + MIME | | n/a | text/x-kelorin | MIME icon | |
| Windows Explorer | | n/a | | Shell icon / thumbnail | |
| GitHub (post-Linguist) | | | Kelorin | language bar color `#FF4D00` | Only after merge |
| Sublime / TextMate | | | | | Grammar load |

## Quick probes

```sh
# macOS type
mdls -name kMDItemContentType examples/hello.kn

# Linguist gate (do not PR early)
sh integrations/grammars/linguist/check-usage.sh

# Editor package present
ls -l Packages/Kelorin-Language.vsix
```
