/*
 * KELORIN | Bytecode boundary tests
 *
 * Purpose
 *   Reject malformed module records before they can reach the virtual machine.
 *
 * © Orbis Elite, Inc.
 */
#include "../compiler/program.h"
#include <string.h>

static FILE *fixture;

static int verify(unsigned variant) {
    /* The fixture and allocation arena remain valid across diagnostic longjmp. */
    volatile int loading = 0;
    kn_path = "bytecode-test";
    if (setjmp(kn_panic)) {
        if (fixture) { fclose(fixture); fixture = NULL; }
        kn_release();
        return loading && variant != 0;
    }
    KnProgram *p = kn_alloc(sizeof *p);
    p->constant_count = 1;
    p->constants[0] = "source.kn";
    p->module_count = 1;
    p->code_count = 1;
    p->code[0] = (KnInstruction){OP_HALT, 0, 1, 1, 0};
    switch (variant) {
        case 1: p->modules[0].path = 1; break;
        case 2: p->modules[0].entry = 1; break;
        case 3: p->code[0].module = 1; break;
        case 4: p->code[0].op = OP_IMPORT; p->code[0].operand = 1; break;
        case 5: p->code[0].op = OP_MEMBER; p->code[0].operand = 1; break;
        case 9: p->code[0].op = OP_LIST; p->code[0].operand = KN_LIST_LITERAL_LIMIT + 1; break;
        case 6: p->code[0].op = OP_EXPORT; p->code[0].operand = 1; break;
    }
    fixture = tmpfile();
    if (!fixture) { kn_release(); return 0; }
    kn_save(p, fixture);
    if (variant == 7 || variant == 8) {
        unsigned char count[4] = {variant == 7 ? 0 : KN_MODULE_LIMIT + 1, 0, 0, 0};
        /* Header, constant count, text length, and the single text payload. */
        if (fseek(fixture, 16 + (long)strlen(p->constants[0]), SEEK_SET) ||
            fwrite(count, 1, sizeof count, fixture) != sizeof count) {
            fclose(fixture); fixture = NULL; kn_release(); return 0;
        }
    }
    if (variant == 10) {
        rewind(fixture);
        if (fwrite("KELBC003", 1, 8, fixture) != 8) {
            fclose(fixture); fixture = NULL; kn_release(); return 0;
        }
    }
    rewind(fixture);
    loading = 1;
    (void)kn_load(fixture);
    fclose(fixture); fixture = NULL; kn_release();
    return variant == 0;
}

int main(void) {
    for (unsigned variant = 0; variant < 11; ++variant)
        if (!verify(variant)) { fprintf(stderr, "Bytecode boundary case %u failed\n", variant); return 1; }
    puts("PASS: 11 bytecode boundary cases; valid record accepted and malformed module references rejected.");
    return 0;
}
