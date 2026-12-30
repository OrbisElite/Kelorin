# Language registry submission kit

© Orbis Elite, Inc.

Code hosts name and colour a language only after a public registry lists it.
This folder holds what the submission needs. **Nothing has been submitted, and
the usage requirement has not been shown to be met.**

| File | Purpose |
| --- | --- |
| `languages.yml.fragment` | Definition entry |
| `samples/` | Real source files, kept equal to their originals by `sync.cjs` |
| `../grammars/kelorin.tmLanguage.json` | Highlighting grammar (MIT) |
| `SUBMISSION.md` | Text for the pull request, with the open fields marked |
| `JUSTIFICATION.md` | Requirements, evidence, and what is still missing |
| `check-usage.sh` | Prints the search that measures public use |

## Submitting

1. Run `sh check-usage.sh` and record the numbers. Stop here if they are below
   the requirement: the registry closes such requests.
2. Decide on the licence of the samples (see `JUSTIFICATION.md`).
3. Publish the current grammar in the public grammar repository.
4. Fork the [registry](https://github.com/github-linguist/linguist), insert the
   entry, and copy the samples to `samples/Kelorin/`.
5. Run its `script/add-grammar` with the address of the grammar repository, then
   its `script/update-ids`.
6. Run its tests, then open the request with the text of `SUBMISSION.md`.
