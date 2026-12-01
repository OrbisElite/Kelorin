# Add Kelorin language

© Orbis Elite, Inc. — draft for github-linguist/linguist (fill before opening).

## Checklist

- [ ] PR uses the upstream Linguist template completely
- [ ] `languages.yml` entry added from `languages.yml.fragment` (omit `language_id`; run upstream `script/update-ids`)
- [ ] Grammar added via `script/add-grammar https://github.com/OrbisElite/kelorin-textmate`
- [ ] Samples copied from `integrations/grammars/samples/` with license notes
- [ ] GitHub search evidence linked (non-fork) for `extension:kn`
- [ ] Usage gate met: at least **2000** indexed `.kn` files across a reasonable spread of repositories

## Search evidence

Primary query (paste live result URL when opening the PR):

```text
extension:kn -fork:true
```

Record counts here before opening:

| Metric | Value | Date |
| --- | --- | --- |
| Indexed `.kn` files (non-fork) | _pending_ | |
| Distinct repositories (approx.) | _pending_ | |

## Grammar

- Repository: https://github.com/OrbisElite/kelorin-textmate
- License: MIT
- Scope: `source.kelorin`
- Color: `#FF4D00`

## Samples

Real Kelorin compiler/library modules (not hello-world). License: same as the
Kelorin project / MIT for grammar samples as stated per file when submitted.

## Notes

Do not open this PR while the usage gate is unmet. Upstream closes new-language
PRs that lack sufficient public usage.
