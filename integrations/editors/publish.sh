#!/bin/sh
# © Orbis Elite, Inc.
# Publish Kelorin-Language.vsix to the editor marketplace when credentials exist.
set -eu
directory=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$directory/../.." && pwd)
vsix=${1:-"$root/Packages/Kelorin-Language.vsix"}
case "$vsix" in /*) ;; *) printf '%s\n' 'Use an absolute VSIX path.' >&2; exit 1;; esac
test -f "$vsix" || { printf '%s\n' "Missing package: $vsix" >&2; exit 1; }

if ! command -v npx >/dev/null 2>&1; then
  printf '%s\n' 'npx is required to publish.' >&2
  exit 1
fi

if test -z "${VSCE_PAT:-}" && test -z "${OVSX_PAT:-}"; then
  cat <<'EOF' >&2
No publisher token in the environment.

Prepare:
  1. Create publisher identity "orbis-elite" on the marketplace account.
  2. Export VSCE_PAT (marketplace) and/or OVSX_PAT (Open VSX).
  3. Rebuild: sh integrations/editors/build.sh "$PWD/Packages/Kelorin-Language.vsix"
  4. Re-run: sh integrations/editors/publish.sh

This script does not invent credentials or claim a live listing.
EOF
  exit 2
fi

if test -n "${VSCE_PAT:-}"; then
  printf '%s\n' "Publishing to marketplace via vsce: $vsix"
  npx --yes @vscode/vsce publish --packagePath "$vsix" --pat "$VSCE_PAT"
fi

if test -n "${OVSX_PAT:-}"; then
  printf '%s\n' "Publishing to Open VSX: $vsix"
  npx --yes ovsx publish "$vsix" -p "$OVSX_PAT"
fi

printf '%s\n' 'Publish command finished. Confirm the listing in the publisher dashboard.'
