#!/bin/sh
# ==========================================================================
# KELORIN / TLS acceptance
#
# File     : tests/tls.sh
# Purpose  : Check certificates, handshakes, transfers, truncation, time limits,
#            cancellation, and many sessions in every execution path.
# Contract : Loopback only, with certificates created for this run. Every path
#            and every host library must print the same text.
#            KELORIN_TLS_TEST_LIBRARIES may name further library directories,
#            separated by colons.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
data="$root/tests/data/tls"
unset KELORIN_TLS_LIBRARY

for tool in python3 "${OPENSSL:-openssl}"; do
    if ! command -v "$tool" > /dev/null; then printf 'SKIP: TLS tests need %s.\n' "$tool"; exit 0; fi
done
if ! python3 -c 'import ssl' 2> /dev/null; then printf 'SKIP: TLS tests need python3 with TLS.\n'; exit 0; fi

work=$(mktemp -d)
peers=
trap 'if [ -n "$peers" ]; then kill "$peers" 2>/dev/null || :; fi; rm -r "$work"' EXIT HUP INT TERM
files="$work/test files"
mkdir "$files"
if ! sh "$data/authority.sh" "$files" > "$work/log" 2>&1; then cat "$work/log"; exit 1; fi

for name in sessions clients; do
    "$compiler" format "$data/$name.kn" --check
    "$compiler" compile "$data/$name.kn" -o "$work/$name-bytecode" > /dev/null
done
paths=bytecode
case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64)
        paths="bytecode native stressed small"
        for name in sessions clients; do
            "$compiler" native build "$data/$name.kn" -o "$work/$name-native" > /dev/null
            KELORIN_STRESS_COMPILER=$compiler sh "$root/tests/native-stress.sh" native build "$data/$name.kn" -o "$work/$name-stressed" > /dev/null
            # Task stacks of 64 KiB, about half of what is reserved for the host
            # alone, show that the reserve is large enough. This program also
            # leaves the decision about trust to the library on every host.
            "$compiler" native emit "$data/$name.kn" -o "$work/$name.s" > /dev/null
            python3 - "$work/$name.s" <<'PY'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read()
size = re.search(r"Lkn_task_reserve:\n(?:.*\n){1,2}?\s+movq \$(\d+), %rsi", text).group(1)
assert int(size) > 65536 + 16384
text = re.sub(r"\b%s\b" % size, str(65536 + 16384), text)
open(sys.argv[1], "w", encoding="utf-8").write(text.replace("Lkn_tls_system_trust: .quad 1", "Lkn_tls_system_trust: .quad 0"))
PY
            if [ "$(uname -s)" = Linux ]; then cc "$work/$name.s" -o "$work/$name-small" -Wl,--as-needed -ldl
            else cc "$work/$name.s" -o "$work/$name-small"; fi
        done
        ;;
    *) printf 'SKIP: native TLS requires an x86-64 target host.\n' ;;
esac

start() {
    program=$1
    shift
    if [ "$path" = bytecode ]; then "$compiler" execute "$work/$program-bytecode" -- "$@"; return; fi
    "$work/$program-$path" "$@"
}

path=bytecode
if start sessions states "$files" 1 2>&1 | grep -q 'tls_unavailable\|assertion'; then
    printf 'SKIP: TLS tests need a TLS library of the host with server support.\n'
    exit 0
fi

mkfifo "$work/hold"
python3 "$data/peers.py" "$files" "$work/ports" < "$work/hold" & peers=$!
exec 9> "$work/hold"
turns=0
while [ ! -s "$work/ports" ]; do
    turns=$((turns + 1))
    test "$turns" -lt 100
    sleep 0.1
done

check() {
    label=$1
    for role in 'arguments 1' 'certificates 1' 'states 1' 'waits 1' 'transfers 4000000' 'crowd 60' 'churn 5'; do
        printf '== %s\n' "$role"
        start sessions "${role% *}" "$files" "${role#* }" 2>&1
    done > "$work/output"
    diff -u "$data/sessions.txt" "$work/output"
    printf 'PASS: TLS sessions: %s, %s\n' "$path" "$label"
}

meet() {
    # Stress mode collects at every allocation, so it receives a smaller body.
    size=12000
    if [ "$path" = stressed ]; then size=40; fi
    start clients "$files" "$work/ports" "$size" > "$work/output" 2>&1
    diff -u "$data/clients.txt" "$work/output"
    printf 'PASS: TLS clients: %s, %s\n' "$path" "$1"
}

for path in $paths; do
    check 'host library'
    meet 'host library'
    old_separator=$IFS
    IFS=:
    for folder in ${KELORIN_TLS_TEST_LIBRARIES:-}; do
        IFS=$old_separator
        KELORIN_TLS_LIBRARY=$folder
        export KELORIN_TLS_LIBRARY
        check "$folder"
        meet "$folder"
        unset KELORIN_TLS_LIBRARY
    done
    IFS=$old_separator
    if [ "$(uname -s)" = Darwin ]; then
        KELORIN_TLS_LIBRARY=system
        export KELORIN_TLS_LIBRARY
        meet 'system framework'
        unset KELORIN_TLS_LIBRARY
    fi
    KELORIN_TLS_LIBRARY=none
    export KELORIN_TLS_LIBRARY
    # The program must finish. A blocking read here once stalled the Linux run.
    python3 - "$path" "$compiler" "$work" "$files" <<'PY'
import os, subprocess, sys
path, compiler, work, files = sys.argv[1:]
if path == "bytecode":
    command = [compiler, "execute", os.path.join(work, "sessions-bytecode"), "--", "arguments", files, "1"]
else:
    command = [os.path.join(work, "sessions-" + path), "arguments", files, "1"]
try:
    done = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=20)
except subprocess.TimeoutExpired as expired:
    sys.stderr.write((expired.stdout or b"").decode("utf-8", "replace"))
    sys.exit("TLS unavailable check timed out: " + path)
text = done.stdout.decode("utf-8", "replace")
needle = "tls_unavailable: No usable TLS library was found on this host."
if done.returncode != 0 or needle not in text:
    sys.stderr.write(text)
    sys.exit("TLS unavailable check failed: " + path)
if "plain read before accept: tls_unusable:" not in text:
    sys.stderr.write(text)
    sys.exit("TLS unavailable check left the connection usable: " + path)
PY
    unset KELORIN_TLS_LIBRARY
    printf 'PASS: TLS is unavailable without a library: %s\n' "$path"
done

exec 9>&-
wait "$peers"
peers=
printf 'PASS: no request was sent in plain text\n'

# Memory must not depend on the number of sessions. The host library keeps growing
# its own pools for about the first 200 rounds of 15 sessions.

for path in $paths; do
    if [ "$path" = stressed ]; then continue; fi
    if [ "$path" = bytecode ]; then set -- "$compiler" execute "$work/sessions-bytecode" --; else set -- "$work/sessions-$path"; fi
    python3 - "$files" "$@" <<'PY'
import os, resource, subprocess, sys
files, command = sys.argv[1], sys.argv[2:]
unit = 1 if sys.platform == "darwin" else 1024
def most(rounds):
    child = subprocess.Popen(command + ["churn", files, str(rounds)], stdout=subprocess.PIPE)
    assert child.stdout.read() == b"churned\n"
    _, status, usage = os.wait4(child.pid, 0)
    assert status == 0, status
    return usage.ru_maxrss * unit // 1024
# One pair of peak measurements is noisy on Linux. A leak grows on every pair.
growth = []
for _ in range(2):
    few, many = most(200), most(500)
    growth.append(many - few)
if min(growth) > 1000:
    sys.exit("3000 sessions need more memory than 7500 by %s KiB" % growth)
print("PASS: 4500 more sessions add %d KiB: %s" % (min(growth), os.path.basename(command[0])))
PY
done
printf 'TLS acceptance passed.\n'
