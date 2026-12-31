#!/bin/sh
# © Orbis Elite, Inc.
# Linux x86-64 evidence in Docker. Streams progress line-by-line (no silent buffer).
set -eu
set -o pipefail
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

echo "Linux verify mode=$mode image=$image toolchain=${KELORIN_LINUX_TOOLCHAIN:-1.75.0}"
echo "Log: $log"

# shellcheck disable=SC2016
# The repository pin may be newer. This run proves the Linux minimum unless overridden.
toolchain=${KELORIN_LINUX_TOOLCHAIN:-1.75.0}
docker run --rm \
  --memory=1536m \
  -e KELORIN_VERIFY_MODE="$mode" \
  -e RUSTUP_TOOLCHAIN="$toolchain" \
  -v "$root:/work:ro" \
  -w /tmp/kelorin \
  "$image" \
  bash -lc '
    set -euo pipefail
    export DEBIAN_FRONTEND=noninteractive
    echo "[1/5] apt build-essential, TLS library, and test tools"
    apt-get update -qq
    apt-get install -y -qq build-essential libssl3 openssl python3 tar >/dev/null
    echo "[2/5] copy source tree"
    mkdir -p /tmp/kelorin
    # The suite checks repository samples, editor files, and licenses, not only the compiler.
    tar -C /work --exclude=./build --exclude=./.git -cf - . | tar -C /tmp/kelorin -xf -
    cd /tmp/kelorin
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
grep -F "[done] identity=" "$log" >/dev/null
if test "$mode" = full; then
  grep -F "TLS acceptance passed." "$log" >/dev/null
  grep -F "https acceptance passed." "$log" >/dev/null
fi
if grep -F "make: ***" "$log" >/dev/null; then
  echo "Linux verify failed: $log" >&2
  exit 1
fi
cp "$log" "$out/linux-verify-latest.log"
echo "PASS: Linux verify ($mode) -> $log"
