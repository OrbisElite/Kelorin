#!/bin/sh
# ==========================================================================
# KELORIN / Registry usage requirement
#
# File     : integrations/registry/check-usage.sh
# Purpose  : Print the search that measures public use of `.kn` files.
# Contract : Uses no network. The search needs a signed-in browser session,
#            so its result is read and recorded by a person.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
cat <<'TEXT'
Kelorin / public usage of .kn files

Required : at least 2000 files in the last year, forks excluded, spread over
           many owners. Files of the language's own organization may not count.
Search   : NOT is:fork path:*.kn
Open     : https://github.com/search?type=code&q=NOT+is%3Afork+path%3A*.kn

1. Sign in, open the link, and read the number of files.
2. Look at several pages: are the files Kelorin source, and whose are they?
3. Repeat with your own organization excluded: add  NOT org:OrbisElite
4. Record numbers and date in integrations/registry/SUBMISSION.md.
TEXT
