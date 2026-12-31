#!/bin/sh
# ==========================================================================
# KELORIN / Kelorin-authored compiler workflows
#
# File     : tests/kelorin-compiler.sh
# Purpose  : Verify opt-in compilation, execution, filesystem boundaries, and errors.
# Contract : Existing outputs and original source files remain unchanged.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler="$root/build/kelorin"
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT HUP INT TERM
count=0

passed() { count=$((count+1)); printf 'PASS: compiler %s\n' "$1"; }
rejected() {
    expected=$1
    shift
    if "$compiler" --compiler=kelorin "$@" > "$work/stdout" 2> "$work/stderr"; then
        printf 'Unexpected success: %s\n' "$*" >&2
        exit 1
    fi
    if ! grep -F "$expected" "$work/stderr" > /dev/null; then
        cat "$work/stderr" >&2
        exit 1
    fi
    passed "$expected"
}

"$compiler" run "$root/examples/compiler/main.kn" > "$work/native"
"$compiler" --compiler=kelorin run "$root/examples/compiler/main.kn" > "$work/authored"
cmp "$work/native" "$work/authored"
passed module_execution
"$compiler" --compiler=kelorin check "$root/examples/compiler/main.kn" > "$work/checked"
test ! -s "$work/checked"
passed check_is_inert
"$compiler" --compiler=kelorin compile "$root/examples/compiler/main.kn" -o "$work/first.kbc"
"$compiler" --compiler=kelorin compile "$root/examples/compiler/main.kn" -o "$work/second.kbc"
cmp "$work/first.kbc" "$work/second.kbc"
passed deterministic_output
"$compiler" execute "$work/first.kbc" > "$work/restored"
cmp "$work/native" "$work/restored"
passed bytecode_execution
rejected 'output already exists' compile "$root/examples/compiler/main.kn" -o "$work/first.kbc"
cmp "$work/first.kbc" "$work/second.kbc"
passed existing_output_preserved

# File-writing source must remain inert throughout compilation.

printf 'file_write_text("%s/side-effect.txt", "changed");\n' "$work" > "$work/inert.kn"
"$compiler" --compiler=kelorin compile "$work/inert.kn" -o "$work/inert.kbc"
test ! -e "$work/side-effect.txt"
passed compilation_is_inert
printf 'let broken = ;\n' > "$work/invalid.kn"
rejected 'error:' compile "$work/invalid.kn" -o "$work/invalid.kbc"
test ! -e "$work/invalid.kbc"
passed invalid_source_creates_no_output
printf 'import "absent.kn" as missing;\n' > "$work/missing.kn"
rejected 'cannot resolve import' check "$work/missing.kn"
printf 'import "b.kn" as b;\n' > "$work/a.kn"
printf 'import "a.kn" as a;\n' > "$work/b.kn"
rejected 'link_cycle' check "$work/a.kn"
printf 'import "self.kn" as own;\n' > "$work/self.kn"
rejected 'link_cycle' check "$work/self.kn"
rejected 'regular file' check "$work"
mkfifo "$work/pipe.kn"
rejected 'regular file' check "$work/pipe.kn"
printf '\000' > "$work/nul.kn"
rejected 'UTF-8 without NUL' check "$work/nul.kn"
printf '\377' > "$work/invalid-encoding.kn"
rejected 'UTF-8 without NUL' check "$work/invalid-encoding.kn"
printf '1 / 0;\n' > "$work/runtime.kn"
"$compiler" --compiler=kelorin check "$work/runtime.kn"
rejected 'division by zero' run "$work/runtime.kn"
printf 'import "private.kn" as p; print(p.hidden);\n' > "$work/access.kn"
printf 'let hidden=1;\n' > "$work/private.kn"
rejected 'module member is not exported' run "$work/access.kn"

# Canonical aliases share module initialization and executable identities.

ln -s "$root/examples/compiler" "$work/source-alias"
"$compiler" --compiler=kelorin compile "$work/source-alias/main.kn" -o "$work/alias.kbc"
cmp "$work/alias.kbc" "$work/first.kbc"
passed canonical_source_alias
printf 'var value=0;export fn next(){value=value+1;return value;}\n' > "$work/state.kn"
ln -s "$work/state.kn" "$work/state-alias.kn"
printf 'import "state.kn" as a;import "state-alias.kn" as b;assert(a.next()==1);assert(b.next()==2);\n' > "$work/shared.kn"
"$compiler" --compiler=kelorin run "$work/shared.kn"
passed canonical_dependency_alias
mkdir "$work/detached"
cp "$compiler" "$work/detached/kelorin"
(cd "$work/detached" && ./kelorin --compiler=kelorin run "$root/examples/compiler/main.kn") > "$work/detached.out"
cmp "$work/detached.out" "$work/native"
passed embedded_components
"$compiler" --compiler=kelorin project run "$root/examples/project" > "$work/project.out"
"$compiler" --compiler=kelorin project test "$root/examples/project" > "$work/project-test.out"
"$compiler" --compiler=kelorin project build "$root/examples/project" -o "$work/project.kbc"
(cd "$root/examples/project" && "$compiler" execute "$work/project.kbc") > "$work/project-restored.out"
cmp "$work/project.out" "$work/project-restored.out"
passed project_commands

# Exercise module, source, and output boundaries without evaluating imports.

mkdir "$work/graph"
i=0
while [ "$i" -lt 64 ]; do
    next=$((i+1))
    printf 'import "m%s.kn" as next;\n' "$next" > "$work/graph/m$i.kn"
    i=$next
done
printf '' > "$work/graph/m64.kn"
rejected 'module limit exceeded' check "$work/graph/m0.kn"
printf '' > "$work/graph/m63.kn"
"$compiler" --compiler=kelorin check "$work/graph/m0.kn"
passed sixty_four_module_boundary
awk 'BEGIN { for (i=0;i<66000;i++) printf " "; }' > "$work/large.kn"
rejected 'source limit exceeded' check "$work/large.kn"
ln -s "$work/first.kbc" "$work/output-link.kbc"
rejected 'output already exists' compile "$root/examples/compiler/main.kn" -o "$work/output-link.kbc"
cmp "$work/first.kbc" "$work/second.kbc"
passed output_symlink_preserved
mkdir "$work/space 世界"
cp "$root/examples/compiler/main.kn" "$root/examples/compiler/counter.kn" "$work/space 世界/"
"$compiler" --compiler=kelorin compile "$work/space 世界/main.kn" -o "$work/source-free.kbc"
mv "$work/space 世界" "$work/source-moved"
"$compiler" execute "$work/source-free.kbc" > "$work/source-free.out"
cmp "$work/source-free.out" "$work/native"
passed unicode_paths_and_source_free_execution
mkdir "$work/aggregate"
i=0
while [ "$i" -lt 18 ]; do
    next=$((i+1))
    awk 'BEGIN { for (i=0;i<60000;i++) printf " "; }' > "$work/aggregate/m$i.kn"
    if [ "$i" -lt 17 ]; then printf 'import "m%s.kn" as next;\n' "$next" >> "$work/aggregate/m$i.kn"; fi
    i=$next
done
rejected 'source limit exceeded' check "$work/aggregate/m0.kn"

printf 'PASS: %s Kelorin compiler workflow checks\n' "$count"
