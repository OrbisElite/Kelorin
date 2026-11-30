/*
 * KELORIN | Bytecode execution
 *
 * Purpose
 *   Evaluates instructions, bindings, function calls, and runtime values.
 *
 * Maintenance
 *   Preserve scope rules and checked arithmetic when extending operations.
 *
 * © Orbis Elite, Inc.
 */
#include "value.h"
#include <string.h>
#include <stdlib.h>
#include <inttypes.h>
#include <errno.h>

typedef struct Environment Environment;
typedef struct Binding {
    const char *name;
    Value value;
    int mutable, exported;
    struct Binding *next;
} Binding;
struct Environment { Environment *parent; Binding *bindings; };
struct Closure { const KnFunction *function; Environment *environment; };

typedef struct {
    const KnProgram *program;
    KnInstruction current;
    Value stack[8192];
    size_t count, floor;
    unsigned calls, steps;
    Environment *modules[KN_MODULE_LIMIT];
    unsigned module_state[KN_MODULE_LIMIT];
} Machine;

static void problem(Machine *m, const char *message) { kn_fail(m->current.line, m->current.column, "%s", message); }
static Environment *environment(Environment *parent) {
    Environment *env = kn_alloc(sizeof *env); env->parent = parent; return env;
}
static Binding *find(Environment *env, const char *name) {
    unsigned depth = 0;
    for (; env; env = env->parent) {
        if (++depth > 1024) kn_fail(1, 1, "scope depth limit exceeded");
        for (Binding *b = env->bindings; b; b = b->next) if (!strcmp(b->name, name)) return b;
    }
    return NULL;
}
static void define(Machine *m, Environment *env, const char *name, Value value, int mutable) {
    for (Binding *b = env->bindings; b; b = b->next)
        if (!strcmp(b->name, name)) problem(m, "name already defined in this scope");
    Binding *b = kn_alloc(sizeof *b); *b = (Binding){name, value, mutable, 0, env->bindings}; env->bindings = b;
}
static Value pop(Machine *m) {
    if (m->count <= m->floor) problem(m, "invalid bytecode: operand stack underflow");
    return m->stack[--m->count];
}
static Value peek(Machine *m) {
    if (m->count <= m->floor) problem(m, "invalid bytecode: operand stack underflow");
    return m->stack[m->count - 1];
}
static void push(Machine *m, Value v) {
    if (m->count == sizeof m->stack / sizeof *m->stack) problem(m, "operand stack limit exceeded");
    m->stack[m->count++] = v;
}
static int boolean(Machine *m, Value v) {
    if (v.kind != VALUE_BOOL) problem(m, "condition must be a boolean");
    return v.integer != 0;
}
static Value integer(int64_t v) { return (Value){.kind = VALUE_INT, .integer = v}; }
static Value truth(int v) { return (Value){.kind = VALUE_BOOL, .integer = v != 0}; }

static Value binary(Machine *m, KnOpcode op, Value a, Value b) {
    if (op == OP_EQ || op == OP_NE) {
        if (a.kind != b.kind) problem(m, "equality operands must have the same type");
        int same = a.kind == VALUE_BYTES || a.kind == VALUE_RESULT ? kn_system_equal(a, b) : a.kind == VALUE_TEXT ? !strcmp(a.text, b.text) :
            a.kind == VALUE_FUNCTION ? a.closure == b.closure :
            a.kind == VALUE_LIST ? a.list == b.list : a.kind == VALUE_MAP ? a.map == b.map : a.integer == b.integer;
        return truth(op == OP_EQ ? same : !same);
    }
    if (op == OP_ADD && a.kind == VALUE_TEXT && b.kind == VALUE_TEXT) {
        size_t na = strlen(a.text), nb = strlen(b.text);
        if (na + nb > KN_TEXT_LIMIT) problem(m, "string length limit exceeded");
        char *text = kn_alloc(na + nb + 1);
        memcpy(text, a.text, na); memcpy(text + na, b.text, nb);
        return (Value){.kind = VALUE_TEXT, .text = text};
    }
    if (a.kind != VALUE_INT || b.kind != VALUE_INT) problem(m, "operator requires integer operands");
    int64_t x = a.integer, y = b.integer;
    switch (op) {
        case OP_ADD:
            if ((y > 0 && x > INT64_MAX - y) || (y < 0 && x < INT64_MIN - y)) problem(m, "integer overflow");
            return integer(x + y);
        case OP_SUB:
            if ((y < 0 && x > INT64_MAX + y) || (y > 0 && x < INT64_MIN + y)) problem(m, "integer overflow");
            return integer(x - y);
        case OP_MUL:
            if (x && y && (x > 0 ? (y > 0 ? x > INT64_MAX / y : y < INT64_MIN / x) :
                                    (y > 0 ? x < INT64_MIN / y : x < INT64_MAX / y))) problem(m, "integer overflow");
            return integer(x * y);
        case OP_DIV: case OP_MOD:
            if (!y) problem(m, "division by zero");
            if (x == INT64_MIN && y == -1) problem(m, "integer overflow");
            return integer(op == OP_DIV ? x / y : x % y);
        case OP_LT: return truth(x < y); case OP_LE: return truth(x <= y);
        case OP_GT: return truth(x > y); case OP_GE: return truth(x >= y);
        default: problem(m, "invalid binary instruction");
    }
    return (Value){0};
}

static Value execute(Machine *m, uint32_t pc, Environment *env, int in_function);
static Environment *load_module(Machine *m, uint32_t module);
static Value call(Machine *m, Value target, const Value *args, uint32_t argc) {
    if (target.kind == VALUE_SYSTEM_FUNCTION)
        return kn_system_call((uint32_t)target.integer, args, argc, m->current.line, m->current.column);
    if (target.kind == VALUE_DATA_FUNCTION)
        return kn_data_call((uint32_t)target.integer, args, argc, m->current.line, m->current.column);
    /* Built-ins share ordinary call evaluation and produce runtime diagnostics. */
    if (target.kind == VALUE_LENGTH || target.kind == VALUE_TYPE || target.kind == VALUE_ASSERT) {
        const char *name = target.kind == VALUE_LENGTH ? "length" : target.kind == VALUE_TYPE ? "type_of" : "assert";
        if (argc != 1) kn_fail(m->current.line, m->current.column, "%s expects 1 argument, got %u", name, argc);
        Value value = args[0];
        if (target.kind == VALUE_LENGTH) {
            if (value.kind == VALUE_BYTES) return integer((int64_t)kn_bytes_length(value));
            if (value.kind == VALUE_LIST || value.kind == VALUE_MAP) return integer((int64_t)kn_collection_length(value));
            if (value.kind != VALUE_TEXT) problem(m, "length requires text, list, map, or bytes");
            int64_t count = 0;
            /* Source and bytecode validation guarantee valid UTF-8 text. */
            for (const unsigned char *cursor = (const unsigned char *)value.text; *cursor; ++cursor)
                if ((*cursor & 0xc0) != 0x80) ++count;
            return integer(count);
        }
        if (target.kind == VALUE_ASSERT) {
            if (value.kind != VALUE_BOOL) problem(m, "assert requires a boolean");
            if (!value.integer) problem(m, "assertion failed");
            return (Value){0};
        }
        const char *type = value.kind == VALUE_UNIT ? "unit" : value.kind == VALUE_INT ? "integer"
            : value.kind == VALUE_BOOL ? "boolean" : value.kind == VALUE_TEXT ? "text" : value.kind == VALUE_MODULE ? "module" : value.kind == VALUE_LIST ? "list" : value.kind == VALUE_MAP ? "map" : value.kind == VALUE_BYTES ? "bytes" : value.kind == VALUE_RESULT ? "result" : "function";
        return (Value){.kind = VALUE_TEXT, .text = type};
    }
    if (target.kind == VALUE_PRINT) {
        if (argc != 1) problem(m, "print expects 1 arguments");
        Value v = args[0];
        switch (v.kind) {
            case VALUE_TEXT: puts(v.text); break;
            case VALUE_INT: printf("%" PRId64 "\n", v.integer); break;
            case VALUE_BOOL: puts(v.integer ? "true" : "false"); break;
            case VALUE_UNIT: puts("unit"); break;
            case VALUE_MODULE: puts("<module>"); break;
            case VALUE_LIST: puts("<list>"); break;
            case VALUE_MAP: puts("<map>"); break;
            case VALUE_BYTES: puts("<bytes>"); break;
            case VALUE_RESULT: puts("<result>"); break;
            default: puts("<function>"); break;
        }
        if (ferror(stdout)) problem(m, "output failed");
        return (Value){0};
    }
    if (target.kind != VALUE_FUNCTION) problem(m, "callee is not a function");
    const KnFunction *f = target.closure->function;
    if (argc != f->arity)
        kn_fail(m->current.line, m->current.column, "function expects %u arguments, got %u", f->arity, argc);
    if (++m->calls > 128) problem(m, "function call depth limit exceeded");
    Environment *local = environment(target.closure->environment);
    for (uint32_t i = 0; i < argc; ++i) define(m, local, m->program->constants[f->parameters[i]], args[i], 0);
    Value result = execute(m, f->entry, local, 1);
    --m->calls;
    return result;
}

static Value execute(Machine *m, uint32_t pc, Environment *env, int in_function) {
    const KnProgram *p = m->program;
    Environment *initial = env;
    size_t saved_floor = m->floor, base = m->count;
    m->floor = base;
    for (;;) {
        if (pc >= p->code_count) problem(m, "instruction outside bytecode");
        if (++m->steps > 1000000) problem(m, "bootstrap instruction budget exceeded");
        KnInstruction op = p->code[pc++]; m->current = op;
        kn_path = p->constants[p->modules[op.module].path];
        switch ((KnOpcode)op.op) {
            case OP_INT: {
                char *end; errno = 0; intmax_t n = strtoimax(p->constants[op.operand], &end, 10);
                if (errno || *end || end == p->constants[op.operand] || n < INT64_MIN || n > INT64_MAX) problem(m, "invalid integer constant");
                push(m, integer((int64_t)n)); break;
            }
            case OP_TEXT: push(m, (Value){.kind = VALUE_TEXT, .text = p->constants[op.operand]}); break;
            case OP_TRUE: push(m, truth(1)); break;
            case OP_FALSE: push(m, truth(0)); break;
            case OP_UNIT: push(m, (Value){0}); break;
            case OP_LIST: {
                if (op.operand > m->count - m->floor) problem(m, "invalid bytecode: list operand stack underflow");
                size_t start = m->count - op.operand;
                Value list = kn_list_create(&m->stack[start], op.operand, op.line, op.column);
                m->count = start; push(m, list); break;
            }
            case OP_INDEX: {
                Value index = pop(m), value = pop(m);
                push(m, kn_index(value, index, op.line, op.column)); break;
            }
            case OP_LOAD: {
                Binding *b = find(env, p->constants[op.operand]);
                if (!b) problem(m, "undefined name");
                push(m, b->value); break;
            }
            case OP_IMPORT:
                (void)load_module(m, op.operand);
                m->current = op; kn_path = p->constants[p->modules[op.module].path];
                push(m, (Value){.kind = VALUE_MODULE, .integer = op.operand}); break;
            case OP_MEMBER: {
                Value module = pop(m);
                if (module.kind != VALUE_MODULE) problem(m, "member access requires a module");
                Binding *member = NULL;
                for (Binding *b = m->modules[module.integer]->bindings; b; b = b->next)
                    if (!strcmp(b->name, p->constants[op.operand]) && b->exported) { member = b; break; }
                if (!member) problem(m, "module member is not exported or does not exist");
                push(m, member->value); break;
            }
            case OP_EXPORT: {
                if (in_function || env != m->modules[op.module]) problem(m, "invalid bytecode: export outside module scope");
                Binding *b = find(env, p->constants[op.operand]);
                if (!b) problem(m, "cannot export an undefined name");
                b->exported = 1; break;
            }
            case OP_LET: case OP_VAR: define(m, env, p->constants[op.operand], pop(m), op.op == OP_VAR); break;
            case OP_SET: {
                Binding *b = find(env, p->constants[op.operand]);
                if (!b) problem(m, "undefined name");
                if (!b->mutable) problem(m, "cannot assign to immutable binding");
                b->value = peek(m); break;
            }
            case OP_POP: (void)pop(m); break;
            case OP_ENTER: env = environment(env); break;
            case OP_LEAVE:
                if (env == initial) problem(m, "invalid bytecode: scope underflow");
                env = env->parent; break;
            case OP_NEG: {
                Value v = pop(m);
                if (v.kind != VALUE_INT) problem(m, "operator requires integer operands");
                if (v.integer == INT64_MIN) problem(m, "integer overflow");
                push(m, integer(-v.integer)); break;
            }
            case OP_NOT: push(m, truth(!boolean(m, pop(m)))); break;
            case OP_BOOLEAN: (void)boolean(m, peek(m)); break;
            case OP_ADD: case OP_SUB: case OP_MUL: case OP_DIV: case OP_MOD:
            case OP_EQ: case OP_NE: case OP_LT: case OP_LE: case OP_GT: case OP_GE: {
                Value b = pop(m), a = pop(m); push(m, binary(m, (KnOpcode)op.op, a, b)); break;
            }
            case OP_JUMP: pc = op.operand; break;
            case OP_JUMP_FALSE: if (!boolean(m, pop(m))) pc = op.operand; break;
            case OP_AND: case OP_OR: {
                int b = boolean(m, peek(m));
                if ((op.op == OP_AND && !b) || (op.op == OP_OR && b)) pc = op.operand;
                else (void)pop(m);
                break;
            }
            case OP_FUNCTION: {
                Closure *c = kn_alloc(sizeof *c); c->function = &p->functions[op.operand]; c->environment = env;
                define(m, env, p->constants[c->function->name], (Value){.kind = VALUE_FUNCTION, .closure = c}, 0); break;
            }
            case OP_CALL: {
                Value args[KN_PARAMETER_LIMIT];
                for (uint32_t i = op.operand; i > 0; --i) args[i - 1] = pop(m);
                Value target = pop(m), result = call(m, target, args, op.operand);
                m->current = op; kn_path = p->constants[p->modules[op.module].path]; push(m, result); break;
            }
            case OP_RETURN: {
                if (!in_function) problem(m, "invalid bytecode: return outside function");
                Value value = pop(m);
                m->count = base; m->floor = saved_floor; return value;
            }
            case OP_HALT:
                if (in_function || m->count != base || env != initial) problem(m, "invalid bytecode: unbalanced termination");
                m->floor = saved_floor; return (Value){0};
            default: problem(m, "unknown instruction");
        }
    }
}

/* Each module owns its bindings and is initialized at its first import. */
static Environment *load_module(Machine *m, uint32_t module) {
    if (m->module_state[module] == 1) problem(m, "cyclic module initialization");
    if (m->module_state[module] == 2) return m->modules[module];
    m->module_state[module] = 1;
    Environment *global = environment(NULL); m->modules[module] = global;
    define(m, global, "print", (Value){.kind = VALUE_PRINT}, 0);
    define(m, global, "length", (Value){.kind = VALUE_LENGTH}, 0);
    define(m, global, "type_of", (Value){.kind = VALUE_TYPE}, 0);
    define(m, global, "assert", (Value){.kind = VALUE_ASSERT}, 0);
    for (uint32_t i = 0; i < KN_DATA_FUNCTION_COUNT; ++i)
        define(m, global, kn_data_names[i], (Value){.kind = VALUE_DATA_FUNCTION, .integer = i}, 0);
    for (uint32_t i = 0; i < KN_SYSTEM_FUNCTION_COUNT; ++i)
        define(m, global, kn_system_names[i], (Value){.kind = VALUE_SYSTEM_FUNCTION, .integer = i}, 0);
    (void)execute(m, m->program->modules[module].entry, global, 0);
    m->module_state[module] = 2;
    return global;
}

void kn_run(const KnProgram *p) {
    Machine *m = kn_alloc(sizeof *m); m->program = p; m->current.line = m->current.column = 1;
    Environment *global = load_module(m, 0);
    Binding *main = find(global, "main");
    if (main && main->value.kind == VALUE_FUNCTION) (void)call(m, main->value, NULL, 0);
    if (fflush(stdout)) problem(m, "output failed");
}
