#!/bin/sh
# © Orbis Elite, Inc.
# Linux x86-64 evidence in Docker. Streams progress line-by-line (no silent buffer).
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
image=${KELORIN_LINUX_IMAGE:-rust:1.75.0-bookworm}
mode=${1:-full} # full | smoke
out="$root/build/dist"
mkdir -p "$out"
stamp=$(date -u +%Y%m%dT%H%M%SZ)
log="$out/linux-verify-${stamp}.log"

if ! command -v docker >/dev/null 2>&1; then
  echo "docker not installed" >&2
  exit 2
fi
if ! docker info >/dev/null 2>&1; then
  echo "docker daemon not running" >&2
  exit 2
fi

echo "Linux verify mode=$mode image=$image"
echo "Log: $log"

# shellcheck disable=SC2016
docker run --rm \
  --memory=1536m \
  -e KELORIN_VERIFY_MODE="$mode" \
  -v "$root:/work:ro" \
  -w /tmp/kelorin \
  "$image" \
  bash -lc '
    set -euo pipefail
    export DEBIAN_FRONTEND=noninteractive
    echo "[1/5] apt build-essential"
    apt-get update -qq
    apt-get install -y -qq build-essential >/dev/null
    echo "[2/5] copy source tree"
    cd /tmp/kelorin
    for item in \
      Cargo.toml Makefile LICENSE \
      compiler bootstrap tests library examples preview scripts docs \
      integrations/cocoa integrations/resources \
      benchmarks
    do
      if test -e "/work/$item"; then
        mkdir -p "$(dirname "$item")"
        cp -a "/work/$item" "$item"
      fi
    done
    mkdir -p Assets/Symbols/Desktop Assets/Source/Desktop Assets/Developer/Desktop
    for f in \
      Assets/Symbols/Desktop/kelorin-symbol-orange-transparent.icns \
      Assets/Symbols/Desktop/kelorin-symbol-white-transparent.icns \
      Assets/Source/Desktop/kelorin-source-brand-light-transparent.icns \
      Assets/Developer/Desktop/kelorin-developer-brand-dark-transparent.icns
    do
      if test -f "/work/$f"; then cp -a "/work/$f" "$f"; fi
    done
    export PATH="/usr/local/cargo/bin:$PATH"
    echo "[3/5] toolchain $(rustc --version)"
    echo "[4/5] make engine"
    make engine
    ./build/kelorin identity --json
    if test "${KELORIN_VERIFY_MODE}" = smoke; then
      echo "[5/5] smoke: generations + memory reuse + service + navigate + format"
      sh tests/native-generations.sh
      sh tests/native-reuse.sh
      sh tests/native-service-profile.sh
      sh tests/navigate.sh
      sh tests/format.sh
      sh tests/hardening-corpus.sh
    else
      echo "[5/5] full make test"
      make test
    fi
    echo "[done] identity=$(./build/kelorin identity --json)"
  ' 2>&1 | tee "$log"

grep -F '"compiler":"0.13.0"' "$log" >/dev/null
cp "$log" "$out/linux-verify-latest.log"
echo "PASS: Linux verify ($mode) -> $log"
