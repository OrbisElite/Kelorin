#!/bin/sh
# ==========================================================================
# KELORIN / Native stress compiler
#
# File     : tests/native-stress.sh
# Purpose  : Stand in for the compiler and build native programs in stress mode.
# Contract : Set KELORIN_TEST_EXECUTABLE to this file to stress a native suite.
#
# © Orbis Elite, Inc.
# ==========================================================================

set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
compiler=${KELORIN_STRESS_COMPILER:-"$root/build/kelorin"}

# Everything except an ordinary `native build source -o output` passes through.

if [ "$#" -ne 5 ] || [ "$1 $2 $4" != 'native build -o' ] || [ -e "$5" ]; then
    exec "$compiler" "$@"
fi
stage=$(mktemp -d)
trap 'rm -r "$stage"' EXIT HUP INT TERM
case "$(uname -s)" in
    Linux) target=x86_64-linux ;;
    *) target=x86_64-macos ;;
esac
"$compiler" native emit "$3" "--target=$target" -o "$stage/program.s"

# Turn the switch on, and overwrite whatever each collection frees. Products
# contain neither the poison routine nor a nonzero switch.

python3 - "$stage/program.s" "$stage/stress.s" <<'TRANSFORM'
import sys

SWITCH = "Lkn_heap_stress: .quad 0"
SWEPT = "\nLkn_sweep_done:\n"
STACK_NOTE = ".section .note.GNU-stack"

# At the end of a sweep r12 is the old cell map, r13 the new one, r14 the block
# table, and rbx the heap base. A granule that was allocated is overwritten
# unless the cell containing it survived. Blocks released whole have code zero.
POISON = """
.text
Lkn_test_poison:
    pushq %rdx
    movq Lkn_heap_top(%rip), %r8
    shlq $5, %r8
    movabsq $-6148914691236517206, %r9
Lkn_test_word:
    subq $1, %r8
    jc Lkn_test_done
    movq (%r12,%r8,8), %r10
Lkn_test_bit:
    bsfq %r10, %rcx
    jz Lkn_test_word
    leaq -1(%r10), %rax
    andq %rax, %r10
    movq %r8, %rdi
    shlq $6, %rdi
    orq %rcx, %rdi
    movq %rdi, %rsi
    movq %rdi, %rcx
    shrq $11, %rcx
    movl (%r14,%rcx,8), %ecx
    testl %ecx, %ecx
    jz Lkn_test_check
    movl %edi, %eax
    andl $2047, %eax
    cmpl $64, %ecx
    jae Lkn_test_span
    decl %ecx
    shlq $6, %rcx
    leaq Lkn_classes(%rip), %rdx
    movq 16(%rdx,%rcx), %rcx
    shrq $4, %rcx
    xorl %edx, %edx
    divl %ecx
    subq %rdx, %rsi
    jmp Lkn_test_check
Lkn_test_span:
    subq %rax, %rsi
Lkn_test_check:
    movq %rsi, %rcx
    shrq $6, %rcx
    movq (%r13,%rcx,8), %rcx
    btq %rsi, %rcx
    jc Lkn_test_bit
    shlq $4, %rdi
    movq %r9, (%rbx,%rdi)
    movq %r9, 8(%rbx,%rdi)
    jmp Lkn_test_bit
Lkn_test_done:
    popq %rdx
    ret
"""


def transform(text):
    if text.count(SWITCH) != 1 or text.count(SWEPT) != 1:
        raise SystemExit("assembly does not contain one collector")
    text = text.replace(SWITCH, SWITCH[:-1] + "1")
    text = text.replace(SWEPT, SWEPT + "    call Lkn_test_poison\n")
    if STACK_NOTE in text:
        return text.replace(STACK_NOTE, POISON + STACK_NOTE)
    return text + POISON


with open(sys.argv[1], encoding="utf-8") as source:
    result = transform(source.read())
with open(sys.argv[2], "w", encoding="utf-8") as target:
    target.write(result)
TRANSFORM
cc "$stage/stress.s" -o "$5"
