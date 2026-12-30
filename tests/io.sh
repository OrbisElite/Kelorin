#!/bin/sh
# ==========================================================================
# KELORIN / Io
#
# File     : tests/io.sh
# Purpose  : Verify explicit failures, binary boundaries, and non-
#            destructive file writes.
# Scope    : Independent, general-purpose Kelorin development.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_TEST_EXECUTABLE:-"$root/build/kelorin"}
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
prepare() {
    mkdir "$1" "$1/directory"
    printf 'Hello, 世界' > "$1/input.txt"
    printf 'first\nsecond\n' > "$1/lines.txt"
    printf '\000\377\200A' > "$1/binary.dat"
    printf '\355\240\200' > "$1/invalid.dat"
    printf 'keep' > "$1/protected.txt"
    ln -s protected.txt "$1/link.txt"
    mkfifo "$1/pipe"
}
accept() {
    count=$((count + 1))
    printf '%s\n' "$2" > "$work/$1.kn"
    printf '%b\n' "$3" > "$work/expected"
    prepare "$work/$1-source"
    prepare "$work/$1-bytecode"
    (cd "$work/$1-source" && "$compiler" run "$work/$1.kn") > "$work/actual"
    diff -u "$work/expected" "$work/actual"
    "$compiler" compile "$work/$1.kn" -o "$work/$1.kbc"
    (cd "$work/$1-bytecode" && "$compiler" execute "$work/$1.kbc") > "$work/actual"
    diff -u "$work/expected" "$work/actual"
    test "$(cat "$work/$1-source/protected.txt")" = keep
    test "$(cat "$work/$1-bytecode/protected.txt")" = keep
}
reject() {
    count=$((count + 1))
    printf '%s\n' "$2" > "$work/$1.kn"
    if "$compiler" run "$work/$1.kn" > "$work/out" 2> "$work/error"; then exit 1; fi
    grep -F "$3" "$work/error" > /dev/null
    "$compiler" compile "$work/$1.kn" -o "$work/$1.kbc"
    if "$compiler" execute "$work/$1.kbc" > "$work/out" 2> "$work/bytecode-error"; then exit 1; fi
    cmp "$work/error" "$work/bytecode-error"
}
accept result_success 'let r=result_ok(42);print(result_is_ok(r));print(result_value(r));print(type_of(r));print(r);' 'true\n42\nresult\n<result>'
accept result_failure 'let r=result_error("missing","Try another source.");print(result_is_ok(r));print(result_code(r));print(result_message(r));print(7);' 'false\nmissing\nTry another source.\n7'
accept result_identity 'let r=result_ok(1);let alias=r;print(r==alias);print(r==result_ok(1));' 'true\nfalse'
accept result_reference 'let a=[];let r=result_ok(a);list_append(a,1);print(length(result_value(r)));' '1'
accept byte_values 'let b=bytes([0,128,255]);print(length(b));print(b[0]);print(b[1]);print(b[2]);print(type_of(b));print(b);' '3\n0\n128\n255\nbytes\n<bytes>'
accept bytes_snapshot 'let a=[65];let b=bytes(a);list_set(a,0,66);print(b[0]);let c=bytes_to_list(b);list_set(c,0,67);print(b[0]);' '65\n65'
accept bytes_equality 'print(bytes([])==bytes([]));print(bytes([0,255])==bytes([0,255]));print(bytes([1])==bytes([2]));print(bytes([1])==bytes([]));' 'true\ntrue\nfalse\nfalse'
accept unicode_bytes 'let b=bytes_from_text("世界");print(length(b));print(result_value(bytes_to_text(b)));print(bytes_to_list(b)[0]);' '6\n世界\n228'
accept byte_slice 'let b=bytes([1,2,3]);print(bytes_slice(b,1,3)==bytes([2,3]));print(length(bytes_slice(b,3,3)));' 'true\n0'
accept empty_decode 'print(result_is_ok(bytes_to_text(bytes([]))));print(length(result_value(bytes_to_text(bytes([])))));' 'true\n0'
accept invalid_utf8 'print(result_code(bytes_to_text(bytes([255]))));print(result_code(bytes_to_text(bytes([192,175]))));print(result_code(bytes_to_text(bytes([237,160,128]))));' 'invalid_utf8\ninvalid_utf8\ninvalid_utf8'
accept embedded_nul 'print(result_code(bytes_to_text(bytes([65,0,66]))));' 'invalid_utf8'
accept byte_callable 'let encode=bytes_from_text;print(encode("A")[0]);print(type_of(encode));' '65\nfunction'
reject result_type 'result_is_ok(1);' 'requires a result'
reject result_unwrap 'result_value(result_error("x","failure"));' 'cannot read a success value'
reject result_error_access 'result_code(result_ok(1));' 'cannot read error details'
reject empty_code 'result_error("","message");' 'error code must not be empty'
reject code_type 'result_error(1,"message");' 'error code must be text'
reject message_type 'result_error("x",1);' 'error message must be text'
reject result_arity 'result_ok();' 'expects 1 arguments'
reject byte_receiver 'bytes(1);' 'requires a list of integers'
reject negative_byte 'bytes([-1]);' 'integers from 0 through 255'
reject large_byte 'bytes([256]);' 'integers from 0 through 255'
reject byte_type 'bytes([true]);' 'integers from 0 through 255'
reject byte_index 'print(bytes([])[0]);' 'byte index out of bounds'
reject byte_index_type 'print(bytes([1])[true]);' 'byte index must be an integer'
reject byte_negative_index 'print(bytes([1])[-1]);' 'byte index out of bounds'
reject slice_reverse 'bytes_slice(bytes([1]),1,0);' 'byte slice bounds out of range'
reject slice_type 'bytes_slice(bytes([1]),false,1);' 'byte slice bounds must be integers'
reject slice_end 'bytes_slice(bytes([1]),0,2);' 'byte slice bounds out of range'
reject decode_type 'bytes_to_text("a");' 'byte operation requires bytes'
reject encode_type 'bytes_from_text(1);' 'requires text'
reject file_path_type 'file_read_text(1);' 'file path must be text'
reject file_content_type 'file_write_text("unused.txt",1);' 'requires text'
reject file_bytes_type 'file_write_bytes("unused.dat",[1]);' 'requires bytes'
accept read_text 'let r=file_read_text("input.txt");assert(result_is_ok(r));print(result_value(r));' 'Hello, 世界'
accept read_bytes 'let r=file_read_bytes("binary.dat");assert(result_is_ok(r));print(result_value(r)==bytes([0,255,128,65]));' 'true'
accept missing_file 'print(result_code(file_read_text("absent.txt")));print("continued");' 'not_found\ncontinued'
accept invalid_path 'print(result_code(file_read_text("")));print(result_code(file_write_text("","x")));' 'invalid_path\ninvalid_path'
accept invalid_file_text 'print(result_code(file_read_text("binary.dat")));print(result_code(file_read_text("invalid.dat")));' 'invalid_utf8\ninvalid_utf8'
accept directory 'print(result_code(file_read_bytes("directory")));' 'not_regular'
accept pipe 'print(result_code(file_read_bytes("pipe")));' 'not_regular'
accept read_link 'print(result_value(file_read_text("link.txt")));' 'keep'
accept write_text 'let r=file_write_text("created.txt","Kelorin 世界");print(result_is_ok(r));print(type_of(result_value(r)));print(result_value(file_read_text("created.txt")));' 'true\nunit\nKelorin 世界'
accept write_binary 'let b=bytes([0,1,128,255]);assert(result_is_ok(file_write_bytes("created.dat",b)));print(result_value(file_read_bytes("created.dat"))==b);' 'true'
accept write_empty 'assert(result_is_ok(file_write_bytes("empty.dat",bytes([]))));print(length(result_value(file_read_bytes("empty.dat"))));' '0'
accept existing_file 'print(result_code(file_write_text("protected.txt","replace")));print(result_value(file_read_text("protected.txt")));' 'already_exists\nkeep'
accept existing_link 'print(result_code(file_write_text("link.txt","replace")));print(result_value(file_read_text("protected.txt")));' 'already_exists\nkeep'
accept missing_parent 'print(result_code(file_write_text("absent/file.txt","x")));' 'not_found'
accept invalid_parent 'print(result_code(file_read_text("protected.txt/child")));' 'invalid_path'
# Size boundaries run in one fixture, without embedding large data into source.
mkdir "$work/limits"
dd if=/dev/zero of="$work/limits/maximum.dat" bs=1048576 count=64 2>/dev/null
cp "$work/limits/maximum.dat" "$work/limits/oversize.dat"
printf x >> "$work/limits/oversize.dat"
LC_ALL=C tr '\000' a < "$work/limits/maximum.dat" > "$work/limits/maximum.txt"
cp "$work/limits/maximum.txt" "$work/limits/oversize.txt"
printf a >> "$work/limits/oversize.txt"
cat > "$work/limits.kn" <<'KN'
let binary=file_read_bytes("maximum.dat");
assert(result_is_ok(binary));
assert(length(result_value(binary))==67108864);
assert(result_code(file_read_bytes("oversize.dat"))=="too_large");
assert(result_is_ok(file_read_text("maximum.txt")));
assert(result_code(file_read_text("oversize.txt"))=="too_large");
assert(result_code(bytes_to_text(result_value(binary)))=="invalid_utf8");
print("Size boundaries passed");
KN
(cd "$work/limits" && "$compiler" run "$work/limits.kn") > "$work/source-output"
"$compiler" compile "$work/limits.kn" -o "$work/limits.kbc"
(cd "$work/limits" && "$compiler" execute "$work/limits.kbc") > "$work/bytecode-output"
cmp "$work/source-output" "$work/bytecode-output"
count=$((count + 1))

# Host environment, clock, sleep, stdio, and TCP byte services.
cat > "$work/host.kn" <<'KN'
let missing = env_get("KELORIN_MISSING_ENV_VAR_FOR_TEST");
assert(!result_is_ok(missing));
assert(result_code(missing) == "not_found");
let present = env_get("KELORIN_HOST_PROBE");
assert(result_is_ok(present));
assert(result_value(present) == "foundation");
let before = clock_now_ms();
assert(result_is_ok(sleep_ms(5)));
let after = clock_now_ms();
assert(after >= before);
assert(result_is_ok(stdout_write_bytes(bytes_from_text("host-ok\n"))));
assert(result_code(sleep_ms(-1)) == "invalid_duration");
print("host-env-time");
KN
KELORIN_HOST_PROBE=foundation "$compiler" run "$work/host.kn" > "$work/host.out"
grep -F 'host-ok' "$work/host.out" > /dev/null
grep -F 'host-env-time' "$work/host.out" > /dev/null
count=$((count + 1))

# Fixed-port TCP loopback: server accepts one client and writes a greeting.
port=$((39000 + ($$ % 1000)))
cat > "$work/tcp-server.kn" <<KN
let listener = tcp_listen($port);
assert(result_is_ok(listener));
let server = result_value(listener);
let client = tcp_accept(server);
assert(result_is_ok(client));
let conn = result_value(client);
assert(result_is_ok(tcp_write(conn, bytes_from_text("ping"))));
assert(result_is_ok(tcp_close(conn)));
assert(result_is_ok(tcp_close(server)));
print("server-done");
KN
cat > "$work/tcp-client.kn" <<KN
let started = clock_now_ms();
var connected = result_error("pending", "not yet");
while (!result_is_ok(connected) && clock_now_ms() - started < 2000) {
    connected = tcp_connect("127.0.0.1", $port);
    if (!result_is_ok(connected)) { assert(result_is_ok(sleep_ms(20))); }
}
assert(result_is_ok(connected));
let conn = result_value(connected);
let data = tcp_read(conn, 64);
assert(result_is_ok(data));
assert(result_value(bytes_to_text(result_value(data))) == "ping");
assert(result_is_ok(tcp_close(conn)));
print("client-done");
KN
"$compiler" run "$work/tcp-server.kn" > "$work/tcp-server.out" &
server_pid=$!
set +e
"$compiler" run "$work/tcp-client.kn" > "$work/tcp-client.out"
client_status=$?
set -e
wait "$server_pid" || true
test "$client_status" -eq 0
grep -F 'client-done' "$work/tcp-client.out" > /dev/null
grep -F 'server-done' "$work/tcp-server.out" > /dev/null
count=$((count + 1))

printf 'PASS: %s result/byte/file/host cases, source/bytecode parity, Unicode, size limits, and TCP loopback\n' "$count"
