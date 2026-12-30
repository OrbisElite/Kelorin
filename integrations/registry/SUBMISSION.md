<!-- © Orbis Elite, Inc.  Text for the registry request. Compare it with the
     current template before use:
     https://github.com/github-linguist/linguist/blob/main/.github/PULL_REQUEST_TEMPLATE.md
     Replace every OPEN field. Do not submit while one remains. -->

## Description

This adds **Kelorin**, a general-purpose programming language with the file
extension `.kn`.

## Checklist

- [ ] **I am adding a new language.**
  - [ ] The extension of the new language is used in hundreds of repositories.
    - Search results for each extension:
      - https://github.com/search?type=code&q=NOT+is%3Afork+path%3A*.kn+fn
      - Files found: OPEN — Date: OPEN
      - Owners other than the language's own organization: OPEN
  - [ ] I have included a real-world usage sample for all extensions added:
    - Sample sources: OPEN (public address of each file)
      - `collections.kn`, `math.kn`: standard library
      - `data_main.kn`: example program
      - `lexer.kn`, `parser.kn`: compiler
    - Sample licence: OPEN
  - [ ] I have included a syntax highlighting grammar:
    https://github.com/OrbisElite/kelorin-textmate (MIT)
  - [ ] I have added a colour
    - Hex value: `#FF4D00`
    - Rationale: the ember orange of the Kelorin symbol
  - [ ] I have updated the heuristics to distinguish the language from others
    using the same extension: not needed, no other language lists `.kn`.
