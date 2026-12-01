#!/bin/sh
# © Orbis Elite, Inc.
# Prints the Linguist usage gate and the search URL to measure public .kn usage.
set -eu
gate=${KELORIN_LINGUIST_FILE_GATE:-2000}
query='extension:kn -fork:true'
# URL-encode spaces and colon for a pasteable search link
encoded=$(printf '%s' "$query" | sed -e 's/ /+/g' -e 's/:/%3A/g')
url="https://github.com/search?q=${encoded}&type=code"

cat <<EOF
Kelorin → GitHub language-registry usage gate
© Orbis Elite, Inc.

Required (non-fork code search): >= ${gate} files for extension .kn
Search query: ${query}
Open: ${url}

Open the URL, read the result count, and only then consider a Linguist PR.
This script cannot scrape authenticated search totals reliably from CI.
EOF
