/*
 * KELORIN | Compiler and runtime interface
 *
 * Purpose
 *   Defines shared program structures, instructions, and function contracts.
 *
 * Maintenance
 *   Changes to shared structures must remain consistent with bytecode handling.
 *
 * © Orbis Elite, Inc.
 */
#ifndef KELORIN_PROGRAM_H
#define KELORIN_PROGRAM_H

#include <stdint.h>
#include <stddef.h>
#include <setjmp.h>
#include <stdio.h>

#define KN_SOURCE_LIMIT (4u * 1024u * 1024u)
#define KN_TEXT_LIMIT 65536u
#define KN_CODE_LIMIT 65536u
#define KN_CONSTANT_LIMIT 16384u
#define KN_FUNCTION_LIMIT 1024u
#define KN_PARAMETER_LIMIT 64u
#define KN_MODULE_LIMIT 64u
#define KN_BYTES_LIMIT (1024u * 1024u)
#define KN_COLLECTION_LIMIT 65536u
#define KN_LIST_LITERAL_LIMIT 256u

typedef enum {
    OP_INT, OP_TEXT, OP_TRUE, OP_FALSE, OP_UNIT, OP_LOAD,
    OP_LET, OP_VAR, OP_SET, OP_POP, OP_ENTER, OP_LEAVE,
    OP_ADD, OP_SUB, OP_MUL, OP_DIV, OP_MOD, OP_NEG, OP_NOT,
    OP_EQ, OP_NE, OP_LT, OP_LE, OP_GT, OP_GE, OP_BOOLEAN,
    OP_JUMP, OP_JUMP_FALSE, OP_AND, OP_OR, OP_FUNCTION,
    OP_CALL, OP_RETURN, OP_HALT, OP_IMPORT, OP_MEMBER, OP_EXPORT, OP_LIST, OP_INDEX, OP_COUNT
} KnOpcode;

typedef struct {
    uint32_t op, operand, line, column, module;
} KnInstruction;

typedef struct {
    uint32_t name, arity, entry;
    uint32_t parameters[KN_PARAMETER_LIMIT];
} KnFunction;

typedef struct {
    uint32_t path, entry;
} KnModule;

typedef struct {
    uint32_t module_count;
    KnModule modules[KN_MODULE_LIMIT];
    uint32_t constant_count, code_count, function_count;
    char *constants[KN_CONSTANT_LIMIT];
    KnInstruction code[KN_CODE_LIMIT];
    KnFunction functions[KN_FUNCTION_LIMIT];
} KnProgram;

extern jmp_buf kn_panic;
extern const char *kn_path;
void *kn_alloc(size_t size);
void kn_release(void);
_Noreturn void kn_fail(uint32_t line, uint32_t column, const char *format, ...);
char *kn_read_source(const char *path);
int kn_valid_utf8(const unsigned char *bytes, size_t length);
KnProgram *kn_compile(const char *source);
KnProgram *kn_load(FILE *file);
void kn_save(const KnProgram *program, FILE *file);
void kn_run(const KnProgram *program);

#endif
