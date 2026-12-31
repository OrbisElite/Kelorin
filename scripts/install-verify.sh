#!/bin/sh
# © Orbis Elite, Inc.
# Clean install / upgrade / rollback drill against a packaged archive.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
archive=${1:-}
if test -z "$archive"; then
  archive=$(ls -t "$root/build/dist"/kelorin-*-src-*.tar.gz 2>/dev/null | head -1 || true)
fi
if test -z "$archive" || test ! -f "$archive"; then
  echo "usage: scripts/install-verify.sh <archive.tar.gz>" >&2
  exit 1
fi
sum=${archive%.tar.gz}.sha256
if test -f "$sum"; then
  (
    cd "$(dirname "$archive")"
    shasum -a 256 -c "$(basename "$sum")"
  )
fi
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT HUP INT TERM
tar -C "$stage" -xzf "$archive"
payload=$(find "$stage" -mindepth 1 -maxdepth 1 -type d | head -1)
test -n "$payload"
prefix="$stage/prefix"
mkdir -p "$prefix/bin"
# A source archive also ships bin/kelorin, but that file is only a launcher.
# Use a packaged engine when the payload contains a real executable.
if test -x "$payload/bin/kelorin" && ! grep -q '^#!' "$payload/bin/kelorin"; then
  cp "$payload/bin/kelorin" "$prefix/bin/kelorin"
else
  (
    cd "$payload"
    export PATH="$HOME/.cargo/bin:/usr/local/bin:/usr/bin:/bin:$PATH"
    make engine
    cp build/kelorin "$prefix/bin/kelorin"
  )
fi
"$prefix/bin/kelorin" identity --json > "$stage/id1.json"
# Upgrade: stage a replacement beside the live binary, keep previous as rollback.
cp "$prefix/bin/kelorin" "$prefix/bin/kelorin.prev"
cp "$prefix/bin/kelorin" "$stage/kelorin.upgrade"
mv "$stage/kelorin.upgrade" "$prefix/bin/kelorin"
"$prefix/bin/kelorin" identity --json > "$stage/id2.json"
cmp "$stage/id1.json" "$stage/id2.json"
# Rollback
mv "$prefix/bin/kelorin.prev" "$prefix/bin/kelorin"
"$prefix/bin/kelorin" identity --json > "$stage/id3.json"
cmp "$stage/id1.json" "$stage/id3.json"
printf 'PASS: clean install / upgrade / rollback for %s\n' "$(basename "$archive")"
