/*
 * KELORIN | Program storage
 *
 * Purpose
 *   Manages allocations, diagnostics, source loading, and bytecode persistence.
 *
 * Maintenance
 *   Validate serialized inputs before execution; keep format changes explicit.
 *
 * © Orbis Elite, Inc.
 */
#include "program.h"
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <errno.h>

typedef struct Allocation {
    struct Allocation *next;
    void *value;
} Allocation;

jmp_buf kn_panic;
const char *kn_path = "kelorin";
static Allocation *allocations;
static size_t allocated;

_Noreturn void kn_fail(uint32_t line, uint32_t column, const char *format, ...) {
    va_list args;
    fprintf(stderr, "%s:%u:%u: error: ", kn_path, line, column);
    va_start(args, format);
    vfprintf(stderr, format, args);
    va_end(args);
    fputc('\n', stderr);
    longjmp(kn_panic, 1);
}

void *kn_alloc(size_t size) {
    if (size > 128u * 1024u * 1024u - allocated)
        kn_fail(1, 1, "bootstrap memory limit exceeded");
    Allocation *entry = malloc(sizeof *entry);
    void *value = calloc(size ? size : 1, 1);
    if (!entry || !value) {
        free(entry);
        free(value);
        kn_fail(1, 1, "allocation failed");
    }
    *entry = (Allocation){allocations, value};
    allocations = entry;
    allocated += size;
    return value;
}

void kn_release(void) {
    while (allocations) {
        Allocation *next = allocations->next;
        free(allocations->value);
        free(allocations);
        allocations = next;
    }
    allocated = 0;
}

int kn_valid_utf8(const unsigned char *s, size_t size) {
    size_t i = 0;
    while (i < size) {
        uint32_t cp = s[i++], minimum = 0;
        unsigned count = 0;
        if (!cp) return 0;
        if (cp < 128) continue;
        if (cp >= 0xc2 && cp <= 0xdf) { count = 1; cp &= 31; minimum = 128; }
        else if (cp >= 0xe0 && cp <= 0xef) { count = 2; cp &= 15; minimum = 2048; }
        else if (cp >= 0xf0 && cp <= 0xf4) { count = 3; cp &= 7; minimum = 65536; }
        else return 0;
        while (count--) {
            if (i == size || (s[i] & 0xc0) != 0x80) return 0;
            cp = (cp << 6) | (s[i++] & 63);
        }
        if (cp < minimum || cp > 0x10ffff || (cp >= 0xd800 && cp <= 0xdfff)) return 0;
    }
    return 1;
}

char *kn_read_source(const char *path) {
    FILE *file = fopen(path, "rb");
    if (!file) kn_fail(1, 1, "cannot open source: %s", strerror(errno));
    /* Size each regular source file independently; small modules remain cheap. */
    if (fseek(file, 0, SEEK_END)) { fclose(file); kn_fail(1, 1, "source must be a seekable file"); }
    long extent = ftell(file);
    if (extent < 0 || (unsigned long)extent > KN_SOURCE_LIMIT || fseek(file, 0, SEEK_SET)) {
        fclose(file); kn_fail(1, 1, "source unreadable or larger than 4 MiB");
    }
    char *source = kn_alloc((size_t)extent + 2u);
    size_t size = fread(source, 1, (size_t)extent + 1u, file);
    int failed = ferror(file);
    fclose(file);
    if (failed || size != (size_t)extent) kn_fail(1, 1, "source changed or could not be read completely");
    if (!kn_valid_utf8((unsigned char *)source, size)) kn_fail(1, 1, "source must be UTF-8 without NUL bytes");
    source[size] = 0;
    return source;
}

static uint32_t read_u32(FILE *file) {
    unsigned char b[4];
    if (fread(b, 1, 4, file) != 4) kn_fail(1, 1, "truncated bytecode");
    return (uint32_t)b[0] | (uint32_t)b[1] << 8 | (uint32_t)b[2] << 16 | (uint32_t)b[3] << 24;
}

static void write_u32(FILE *file, uint32_t n) {
    unsigned char b[4] = {(unsigned char)n, (unsigned char)(n >> 8), (unsigned char)(n >> 16), (unsigned char)(n >> 24)};
    if (fwrite(b, 1, 4, file) != 4) kn_fail(1, 1, "cannot write bytecode");
}

void kn_save(const KnProgram *p, FILE *file) {
    if (fwrite("KELBC004", 1, 8, file) != 8) kn_fail(1, 1, "cannot write bytecode");
    write_u32(file, p->constant_count);
    for (uint32_t i = 0; i < p->constant_count; ++i) {
        size_t n = strlen(p->constants[i]);
        write_u32(file, (uint32_t)n);
        if (fwrite(p->constants[i], 1, n, file) != n) kn_fail(1, 1, "cannot write bytecode");
    }
    write_u32(file, p->module_count);
    for (uint32_t i = 0; i < p->module_count; ++i) {
        write_u32(file, p->modules[i].path); write_u32(file, p->modules[i].entry);
    }
    write_u32(file, p->function_count);
    for (uint32_t i = 0; i < p->function_count; ++i) {
        const KnFunction *f = &p->functions[i];
        write_u32(file, f->name); write_u32(file, f->arity); write_u32(file, f->entry);
        for (uint32_t j = 0; j < f->arity; ++j) write_u32(file, f->parameters[j]);
    }
    write_u32(file, p->code_count);
    for (uint32_t i = 0; i < p->code_count; ++i) {
        const KnInstruction *op = &p->code[i];
        write_u32(file, op->op); write_u32(file, op->operand);
        write_u32(file, op->line); write_u32(file, op->column); write_u32(file, op->module);
    }
    if (fflush(file)) kn_fail(1, 1, "cannot flush bytecode");
}

KnProgram *kn_load(FILE *file) {
    char magic[8];
    if (fread(magic, 1, 8, file) != 8 || memcmp(magic, "KELBC004", 8))
        kn_fail(1, 1, "unsupported bytecode; compile source again");
    KnProgram *p = kn_alloc(sizeof *p);
    p->constant_count = read_u32(file);
    if (p->constant_count > KN_CONSTANT_LIMIT) kn_fail(1, 1, "invalid constant count");
    for (uint32_t i = 0; i < p->constant_count; ++i) {
        uint32_t n = read_u32(file);
        if (n > KN_TEXT_LIMIT) kn_fail(1, 1, "bytecode text limit exceeded");
        p->constants[i] = kn_alloc(n + 1u);
        if (fread(p->constants[i], 1, n, file) != n) kn_fail(1, 1, "truncated text");
        if (!kn_valid_utf8((unsigned char *)p->constants[i], n)) kn_fail(1, 1, "invalid bytecode text");
    }
    p->module_count = read_u32(file);
    if (!p->module_count || p->module_count > KN_MODULE_LIMIT) kn_fail(1, 1, "invalid module count");
    for (uint32_t i = 0; i < p->module_count; ++i) {
        p->modules[i].path = read_u32(file); p->modules[i].entry = read_u32(file);
        if (p->modules[i].path >= p->constant_count) kn_fail(1, 1, "invalid module path");
    }
    p->function_count = read_u32(file);
    if (p->function_count > KN_FUNCTION_LIMIT) kn_fail(1, 1, "invalid function count");
    for (uint32_t i = 0; i < p->function_count; ++i) {
        KnFunction *f = &p->functions[i];
        f->name = read_u32(file); f->arity = read_u32(file); f->entry = read_u32(file);
        if (f->name >= p->constant_count || f->arity > KN_PARAMETER_LIMIT) kn_fail(1, 1, "invalid function record");
        for (uint32_t j = 0; j < f->arity; ++j) {
            f->parameters[j] = read_u32(file);
            if (f->parameters[j] >= p->constant_count) kn_fail(1, 1, "invalid parameter name");
        }
    }
    p->code_count = read_u32(file);
    if (!p->code_count || p->code_count > KN_CODE_LIMIT) kn_fail(1, 1, "invalid instruction count");
    for (uint32_t i = 0; i < p->code_count; ++i) {
        KnInstruction *op = &p->code[i];
        op->op = read_u32(file); op->operand = read_u32(file);
        op->line = read_u32(file); op->column = read_u32(file); op->module = read_u32(file);
        if (op->module >= p->module_count) kn_fail(1, 1, "invalid instruction module");
        if (op->op >= OP_COUNT || !op->line || !op->column) kn_fail(1, 1, "invalid instruction");
        if ((op->op == OP_INT || op->op == OP_TEXT || op->op == OP_LOAD || op->op == OP_LET || op->op == OP_VAR || op->op == OP_SET || op->op == OP_MEMBER || op->op == OP_EXPORT) && op->operand >= p->constant_count)
            kn_fail(1, 1, "invalid constant reference");
        if ((op->op == OP_JUMP || op->op == OP_JUMP_FALSE || op->op == OP_AND || op->op == OP_OR) && op->operand >= p->code_count)
            kn_fail(1, 1, "invalid branch target");
        if (op->op == OP_FUNCTION && op->operand >= p->function_count) kn_fail(1, 1, "invalid function reference");
        if (op->op == OP_IMPORT && op->operand >= p->module_count) kn_fail(1, 1, "invalid module reference");
        if (op->op == OP_LIST && op->operand > KN_LIST_LITERAL_LIMIT) kn_fail(1, 1, "invalid list literal size");
        if (op->op == OP_CALL && op->operand > KN_PARAMETER_LIMIT) kn_fail(1, 1, "invalid argument count");
    }
    for (uint32_t i = 0; i < p->module_count; ++i)
        if (p->modules[i].entry >= p->code_count) kn_fail(1, 1, "invalid module entry");
    for (uint32_t i = 0; i < p->function_count; ++i)
        if (p->functions[i].entry >= p->code_count) kn_fail(1, 1, "invalid function entry");
    if (p->code[p->code_count - 1].op != OP_HALT || fgetc(file) != EOF || ferror(file))
        kn_fail(1, 1, "invalid bytecode boundary");
    return p;
}
