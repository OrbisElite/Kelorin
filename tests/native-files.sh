#!/bin/sh
# ==========================================================================
# KELORIN / Native file and argument acceptance
#
# File     : tests/native-files.sh
# Purpose  : Exercise bounded I/O, exact publication, arguments and failures.
# Contract : Isolated destinations; explicit portable and host-specific checks.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler="$root/build/kelorin"
case "$(uname -s):$(uname -m)" in
    Linux:x86_64|Darwin:x86_64) ;;
    *) printf 'SKIP: native file execution requires an x86-64 target host.\n'; exit 0 ;;
esac
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0
passed() { count=$((count + 1)); printf 'PASS: native files %s\n' "$1"; }
cat > "$work/services.kn" <<'SOURCE'
fn required(value) { assert(result_is_ok(value)); return result_value(value); }
fn main() {
    let args=process_arguments();
    let operation=args[0]; let path=args[1];
    if(operation=="read_text") { print(result_code(file_read_text(path))); }
    if(operation=="read_bytes") { print(result_code(file_read_bytes(path))); }
    if(operation=="text") { required(file_write_text(path,"Kelorin 世界\n")); assert(required(file_read_text(path))=="Kelorin 世界\n"); }
    if(operation=="bytes") { let value=bytes([0,255,128,65]); required(file_write_bytes(path,value)); assert(required(file_read_bytes(path))==value); }
    if(operation=="empty") { required(file_write_parts(path,[])); assert(length(required(file_read_bytes(path)))==0); }
    if(operation=="parts") { required(file_write_parts(path,["Kelorin"," / ","世界","\n"])); assert(required(file_read_text(path))=="Kelorin / 世界\n"); }
    if(operation=="write") { print(result_code(file_write_text(path,"replacement"))); }
    if(operation=="canonical") { print(required(path_canonical(path))); }
    if(operation=="canonical_error") { print(result_code(path_canonical(path))); }
    if(operation=="invalid_parts") { file_write_parts(path,["valid",false]); }
    if(operation=="large_parts") { var text="x"; var i=0; while(i<16) {text=text+text; i=i+1;} let parts=[]; i=0; while(i<129) {list_append(parts,text); i=i+1;} file_write_parts(path,parts); }
    if(operation=="exact_parts") { var text="x"; var i=0; while(i<16) {text=text+text; i=i+1;} let parts=[]; i=0; while(i<128) {list_append(parts,text); i=i+1;} required(file_write_parts(path,parts)); }
    if(operation=="exact_read") { assert(length(required(file_read_bytes(path)))==65536); assert(length(required(file_read_text(path)))==65536); }
    if(operation=="descriptor") { var i=0; while(i<200) { required(file_read_text(path)); i=i+1;} }
    if(operation=="race") { let result=file_write_text(path,"complete"); if(result_is_ok(result)) {print("published");} else {assert(result_code(result)=="already_exists"); print("preserved");} }
    if(operation=="fault_write") { let result=file_write_text(path,"complete"); if(result_is_ok(result)) {print("ok");} else {print(result_code(result));} }
    if(operation=="fault_read") { assert(required(file_read_text(path))=="complete"); }
}
SOURCE
"$compiler" native build "$work/services.kn" -o "$work/services" > /dev/null
run() { "$work/services" "$@"; }
check_error() { test "$(run "$1" "$2")" = "$3"; passed "$4"; }
run text "$work/unicode.kn"; passed unicode_text_roundtrip
run bytes "$work/binary"; passed binary_roundtrip
run empty "$work/empty"; passed empty_fragments
run parts "$work/parts"; passed exact_fragment_concatenation
check_error read_text "$work/missing" not_found missing_text
check_error read_bytes "$work/missing" not_found missing_bytes
check_error read_text '' invalid_path empty_read_path
check_error read_bytes "$work" not_regular directory_rejected
mkfifo "$work/pipe"
check_error read_text "$work/pipe" not_regular fifo_rejected
check_error read_text "$work/parts/child" invalid_path nondirectory_parent
printf '\377' > "$work/invalid-text"
check_error read_text "$work/invalid-text" invalid_utf8 invalid_utf8
printf 'a\000b' > "$work/nul-text"
check_error read_text "$work/nul-text" invalid_utf8 nul_text
check_error write "$work/parts" already_exists existing_preserved
test "$(cat "$work/parts")" = 'Kelorin / 世界'
ln -s "$work/parts" "$work/alias"
check_error write "$work/alias" already_exists symlink_preserved
check_error write "$work/no-parent/output" not_found missing_parent
check_error write '' invalid_path empty_write_path
canonical=$(CDPATH= cd "$work" && pwd -P)
test "$(run canonical "$work/alias")" = "$canonical/parts"; passed canonical_symlink
check_error canonical_error "$work/absent" not_found canonical_missing
check_error canonical_error '' invalid_path canonical_empty
if run invalid_parts "$work/invalid-parts" > "$work/err" 2>&1; then exit 1; fi
test ! -e "$work/invalid-parts"; passed invalid_fragment_no_output
if run large_parts "$work/large-parts" > "$work/err" 2>&1; then exit 1; fi
test ! -e "$work/large-parts"; passed excess_fragment_no_output
run exact_parts "$work/exact-parts"
test "$(wc -c < "$work/exact-parts" | tr -d ' ')" -eq 8388608; passed exact_fragment_ceiling
dd if="$work/exact-parts" of="$work/exact-read" bs=65536 count=1 2>/dev/null
run exact_read "$work/exact-read"; passed exact_read_ceiling
cp "$work/exact-read" "$work/excess-read"; printf x >> "$work/excess-read"
check_error read_text "$work/excess-read" too_large excess_text
check_error read_bytes "$work/excess-read" too_large excess_bytes
(ulimit -n 64; run descriptor "$work/parts"); passed descriptor_cleanup
run race "$work/race" > "$work/race-one" & first=$!
run race "$work/race" > "$work/race-two" & second=$!
wait "$first"; wait "$second"
test "$(cat "$work/race")" = complete
test "$(cat "$work/race-one" "$work/race-two" | sort | tr '\n' ' ')" = 'preserved published '
passed concurrent_no_replace
test "$(find "$work" -name '*.kelorin.*' | wc -l | tr -d ' ')" -eq 0; passed staging_cleanup

# Each call returns an independent list; the executable name is excluded.

cat > "$work/arguments.kn" <<'SOURCE'
fn main() { let args=process_arguments(); let fresh=process_arguments(); if(length(args)>0) {list_set(args,0,"changed");} var i=0; while(i<length(fresh)) {print(fresh[i]); i=i+1;} print(length(fresh)); }
SOURCE
"$compiler" native build "$work/arguments.kn" -o "$work/arguments" > /dev/null
"$compiler" compile "$work/arguments.kn" -o "$work/arguments.kbc"
"$work/arguments" '世界' '--flag' > "$work/native.out"
"$compiler" run "$work/arguments.kn" -- '世界' '--flag' > "$work/source.out"
"$compiler" execute "$work/arguments.kbc" -- '世界' '--flag' > "$work/bytecode.out"
printf '世界\n--flag\n2\n' > "$work/expected.out"
cmp "$work/native.out" "$work/expected.out"; passed argument_snapshot
cmp "$work/native.out" "$work/source.out"; passed source_arguments
cmp "$work/native.out" "$work/bytecode.out"; passed bytecode_arguments
test "$("$work/arguments")" = 0; passed empty_arguments
set --; i=0
while [ "$i" -lt 256 ]; do set -- "$@" x; i=$((i + 1)); done
"$work/arguments" "$@" > "$work/args.out"
test "$(tail -1 "$work/args.out")" = 256; passed argument_count_boundary
if "$work/arguments" "$@" extra > "$work/err" 2>&1; then exit 1; fi
passed argument_count_excess
long=$(dd if="$work/exact-read" bs=4096 count=1 2>/dev/null)
"$work/arguments" "$long" > /dev/null; passed argument_length_boundary
if "$work/arguments" "${long}x" > "$work/err" 2>&1; then exit 1; fi
passed argument_length_excess
set --; i=0
while [ "$i" -lt 16 ]; do set -- "$@" "$long"; i=$((i + 1)); done
"$work/arguments" "$@" > /dev/null; passed argument_total_boundary
if "$work/arguments" "$@" x > "$work/err" 2>&1; then exit 1; fi
passed argument_total_excess
invalid=$(printf '\377')
if "$work/arguments" "$invalid" > "$work/err" 2>&1; then exit 1; fi
passed invalid_argument_encoding
if "$compiler" run "$work/arguments.kn" -- "$invalid" > "$work/err" 2>&1; then exit 1; fi
passed bootstrap_argument_encoding

# Fault injection is confined to these child processes on the development ABI.

if [ "$(uname -s)" = Linux ]; then
    cat > "$work/faults.c" <<'SOURCE'
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
static int mode(const char *name) {const char *value=getenv("KELORIN_IO_FAULT"); return value && strcmp(value,name)==0;}
ssize_t read(int fd,void *data,size_t count) {static int once; ssize_t (*next)(int,void*,size_t)=dlsym(RTLD_NEXT,"read"); if(mode("read")) {if(!once++) {errno=EINTR; return -1;} if(count>2) count=2;} return next(fd,data,count);}
ssize_t write(int fd,const void *data,size_t count) {static int once; ssize_t (*next)(int,const void*,size_t)=dlsym(RTLD_NEXT,"write"); if(fd>2 && mode("write")) {if(!once++) {errno=EINTR; return -1;} if(count>2) count=2;} return next(fd,data,count);}
int fsync(int fd) {int (*next)(int)=dlsym(RTLD_NEXT,"fsync"); if(mode("sync")) {errno=EIO; return -1;} return next(fd);}
int close(int fd) {int (*next)(int)=dlsym(RTLD_NEXT,"close"); int result=next(fd); if(fd>2 && mode("close")) {errno=EIO; return -1;} return result;}
int link(const char *a,const char *b) {int (*next)(const char*,const char*)=dlsym(RTLD_NEXT,"link"); if(mode("link")) {errno=EACCES; return -1;} return next(a,b);}
int unlink(const char *path) {int (*next)(const char*)=dlsym(RTLD_NEXT,"unlink"); if(mode("unlink")) {errno=EACCES; return -1;} return next(path);}
SOURCE
    cc -shared -fPIC "$work/faults.c" -ldl -o "$work/faults.so"
    fault() { env LD_PRELOAD="$work/faults.so" KELORIN_IO_FAULT="$1" "$work/services" "$2" "$3"; }
    printf complete > "$work/read-fault"
    fault read fault_read "$work/read-fault"; passed interrupted_short_reads
    test "$(fault write fault_write "$work/write-fault")" = ok
    test "$(cat "$work/write-fault")" = complete; passed interrupted_short_writes
    for kind in sync close link; do
        result=$(fault "$kind" fault_write "$work/$kind-fault")
        case "$kind:$result" in sync:io_error|close:io_error|link:permission_denied) ;; *) exit 1;; esac
        test ! -e "$work/$kind-fault"
        passed "${kind}_failure_no_output"
    done
    test "$(fault unlink fault_write "$work/unlink-fault")" = cleanup_failed
    test "$(cat "$work/unlink-fault")" = complete; passed published_cleanup_failure
fi
printf 'PASS: %s native file and argument checks\n' "$count"
