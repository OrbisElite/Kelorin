# Registry requirements and evidence

© Orbis Elite, Inc.

Checked on 2026-12-30 against the registry's
[contribution rules](https://github.com/github-linguist/linguist/blob/main/CONTRIBUTING.md)
and [language list](https://github.com/github-linguist/linguist/blob/main/lib/linguist/languages.yml)
at revision `ebda35ed17a8c60935e25f0a9845507b1417e479`.

## Is `.kn` free?

Yes, in the registry. At that revision no language lists the extension `.kn`,
the alias `kn`, or the name Kelorin, and the
[content rules](https://github.com/github-linguist/linguist/blob/main/lib/linguist/heuristics.yml)
do not mention the extension. No entry uses the colour `#FF4D00`.

Outside the registry it is **not** free. A search of public code on 2026-12-31
found at least five other language projects that use `.kn`, four of them with
more than 200 files each. The registry will therefore ask for a content rule that
separates Kelorin from them, and none has been written yet.

## Requirements

| Requirement | State |
| --- | --- |
| At least 2000 files with the extension, indexed in the last year, forks excluded | **Not met.** About 11,000 indexed files use the extension, but the same search found none that mention Kelorin |
| Reasonable spread over users and repositories; the language owner's own repositories may be excluded | **Not met.** No public use outside the project was found |
| Not a very new or hobby language without public use | Depends on the two rows above |
| Real samples, neither trivial nor very large | Ready: five files from the library, the examples, and the compiler |
| A stated licence for every sample | **Owner decision**, see below |
| Grammar in a public repository under an accepted licence | MIT. The public copy must be updated first |
| Entry without `language_id` | Ready |
| Reason for the colour | Ready: the ember orange of the Kelorin symbol |

## Licence of the samples

The samples are copies of files covered by the project `LICENSE`, which is
proprietary. The registry redistributes samples, so the owner must first allow
these five files under a licence that permits it, or supply other files.
The public grammar repository already carries earlier copies of the compiler's
`lexer.kn` and `parser.kn` beside an MIT licence. Whether that was intended
should be settled at the same time.

Several samples import modules that are not part of the kit; they are complete
source files, not runnable programs.

## Until the entry exists

The attributes in `.gitattributes` name the language, but a host ignores a name
that its registry does not know. Repositories therefore show `.kn` files as
plain text today, whatever the attributes say.
