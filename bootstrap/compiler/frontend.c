/*
 * KELORIN | Source frontend
 *
 * Purpose
 *   Tokenizes source and translates language constructs into instructions.
 *
 * Maintenance
 *   Keep source locations attached to diagnostics and emitted instructions.
 *
 * © Orbis Elite, Inc.
 */
#ifndef _WIN32
#define _XOPEN_SOURCE 700
#endif
#include "program.h"
#include <string.h>
#include <stdlib.h>
#include <errno.h>
#include <inttypes.h>

enum {
    TK_END = 256, TK_NAME, TK_INT, TK_TEXT, TK_FN, TK_LET, TK_VAR,
    TK_IF, TK_ELSE, TK_WHILE, TK_RETURN, TK_TRUE, TK_FALSE, TK_IMPORT, TK_AS, TK_EXPORT,
    TK_EQ, TK_NE, TK_LE, TK_GE, TK_AND, TK_OR
};

typedef struct { int kind; char *text; uint32_t line, column; } Token;
typedef struct {
    unsigned state[KN_MODULE_LIMIT];
} ModuleGraph;

typedef struct {
    ModuleGraph *graph;
    uint32_t module;
    const char *cursor;
    uint32_t line, column, depth, functions;
    Token current, lookahead;
    KnProgram *program;
} Parser;

static int letter(unsigned char c) { return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '_'; }
static int digit(unsigned char c) { return c >= '0' && c <= '9'; }
static char step(Parser *p) {
    char c = *p->cursor++;
    if (c == '\n') { ++p->line; p->column = 1; } else ++p->column;
    return c;
}

static char *copy_text(const char *start, size_t length) {
    if (length > KN_TEXT_LIMIT) kn_fail(1, 1, "token length limit exceeded");
    char *s = kn_alloc(length + 1);
    memcpy(s, start, length);
    return s;
}

static Token scan(Parser *p) {
    for (;;) {
        while (*p->cursor == ' ' || *p->cursor == '\n' || *p->cursor == '\r' || *p->cursor == '\t') step(p);
        if (p->cursor[0] != '/' || p->cursor[1] != '/') break;
        while (*p->cursor && *p->cursor != '\n') step(p);
    }
    Token t = {TK_END, NULL, p->line, p->column};
    const char *start = p->cursor;
    if (!*start) return t;
    if (letter((unsigned char)*start)) {
        while (letter((unsigned char)*p->cursor) || digit((unsigned char)*p->cursor)) step(p);
        t.text = copy_text(start, (size_t)(p->cursor - start)); t.kind = TK_NAME;
        static const char *words[] = {"fn", "let", "var", "if", "else", "while", "return", "true", "false", "import", "as", "export"};
        for (unsigned i = 0; i < sizeof words / sizeof *words; ++i)
            if (!strcmp(t.text, words[i])) t.kind = TK_FN + (int)i;
        return t;
    }
    if (digit((unsigned char)*start)) {
        while (digit((unsigned char)*p->cursor)) step(p);
        t.kind = TK_INT; t.text = copy_text(start, (size_t)(p->cursor - start));
        return t;
    }
    if (*start == '"') {
        step(p);
        const char *end = p->cursor;
        while (*end && *end != '"') {
            if (*end == '\\' && end[1]) ++end;
            ++end;
        }
        size_t capacity = (size_t)(end - p->cursor);
        if (capacity > KN_TEXT_LIMIT) kn_fail(t.line, t.column, "string length limit exceeded");
        t.text = kn_alloc(capacity + 1); size_t n = 0;
        while (*p->cursor && *p->cursor != '"') {
            char c = step(p);
            if (c == '\n' || c == '\r') kn_fail(t.line, t.column, "string contains an unescaped line break");
            if (c == '\\') {
                if (!*p->cursor) kn_fail(t.line, t.column, "unterminated escape sequence");
                c = step(p);
                switch (c) {
                    case 'n': c = '\n'; break;
                    case 'r': c = '\r'; break;
                    case 't': c = '\t'; break;
                    case '\\': case '"': break;
                    default: kn_fail(t.line, t.column, "unknown string escape");
                }
            }
            t.text[n++] = c;
        }
        if (!*p->cursor) kn_fail(t.line, t.column, "unterminated string");
        step(p); t.kind = TK_TEXT; return t;
    }
    char c = step(p); t.kind = (unsigned char)c;
    if (*p->cursor == '=') {
        switch (c) {
            case '=': t.kind = TK_EQ; step(p); break;
            case '!': t.kind = TK_NE; step(p); break;
            case '<': t.kind = TK_LE; step(p); break;
            case '>': t.kind = TK_GE; step(p); break;
        }
    } else if (c == '&' && *p->cursor == '&') { step(p); t.kind = TK_AND; }
    else if (c == '|' && *p->cursor == '|') { step(p); t.kind = TK_OR; }
    if (t.kind < 256 && !strchr("(){}[];,.+-*/%!<>=", c)) kn_fail(t.line, t.column, "unexpected character");
    return t;
}

static Token advance(Parser *p) {
    Token old = p->current; p->current = p->lookahead; p->lookahead = scan(p); return old;
}
static int match(Parser *p, int kind) { if (p->current.kind != kind) return 0; advance(p); return 1; }
static Token expect(Parser *p, int kind, const char *message) {
    if (p->current.kind != kind) kn_fail(p->current.line, p->current.column, "%s", message);
    return advance(p);
}
static void enter_depth(Parser *p) {
    if (++p->depth > 256) kn_fail(p->current.line, p->current.column, "syntax nesting limit exceeded");
}
static uint32_t constant(Parser *p, char *text) {
    KnProgram *v = p->program;
    for (uint32_t i = 0; i < v->constant_count; ++i) if (!strcmp(text, v->constants[i])) return i;
    if (v->constant_count == KN_CONSTANT_LIMIT) kn_fail(p->current.line, p->current.column, "constant limit exceeded");
    v->constants[v->constant_count] = text;
    return v->constant_count++;
}
static uint32_t emit(Parser *p, KnOpcode op, uint32_t operand, Token t) {
    KnProgram *v = p->program;
    if (v->code_count == KN_CODE_LIMIT) kn_fail(t.line, t.column, "instruction limit exceeded");
    v->code[v->code_count] = (KnInstruction){op, operand, t.line, t.column, p->module};
    return v->code_count++;
}
static void patch(Parser *p, uint32_t at) { p->program->code[at].operand = p->program->code_count; }
static void expression(Parser *p);
static void declaration(Parser *p);
static uint32_t import_module(Parser *p, Token path);

static void primary(Parser *p) {
    Token t = advance(p);
    switch (t.kind) {
        case TK_INT: {
            char *end; errno = 0; (void)strtoimax(t.text, &end, 10);
            if (errno || *end) kn_fail(t.line, t.column, "integer literal out of range");
            emit(p, OP_INT, constant(p, t.text), t); break;
        }
        case TK_TEXT: emit(p, OP_TEXT, constant(p, t.text), t); break;
        case TK_TRUE: emit(p, OP_TRUE, 0, t); break;
        case TK_FALSE: emit(p, OP_FALSE, 0, t); break;
        case TK_NAME: emit(p, OP_LOAD, constant(p, t.text), t); break;
        case '[': {
            uint32_t count = 0;
            if (p->current.kind != ']') {
                do {
                    if (count++ == KN_LIST_LITERAL_LIMIT) kn_fail(t.line, t.column, "list literal limit exceeded");
                    expression(p);
                } while (match(p, ','));
            }
            expect(p, ']', "expected ']' after list elements");
            emit(p, OP_LIST, count, t); break;
        }
        case '(': expression(p); expect(p, ')', "expected ')' after expression"); break;
        default: kn_fail(t.line, t.column, "expected an expression");
    }
    while (p->current.kind == '(' || p->current.kind == '.' || p->current.kind == '[') {
        if (p->current.kind == '[') {
            Token index = advance(p);
            expression(p); expect(p, ']', "expected ']' after index");
            emit(p, OP_INDEX, 0, index); continue;
        }
        if (match(p, '.')) {
            Token member = expect(p, TK_NAME, "expected member name after '.'");
            emit(p, OP_MEMBER, constant(p, member.text), member);
            continue;
        }
        advance(p);
        unsigned count = 0;
        if (p->current.kind != ')') {
            do {
                if (count++ == KN_PARAMETER_LIMIT) kn_fail(t.line, t.column, "argument limit exceeded");
                expression(p);
            } while (match(p, ','));
        }
        expect(p, ')', "expected ')' after arguments"); emit(p, OP_CALL, count, t);
    }
}

static void unary(Parser *p) {
    enter_depth(p);
    if (p->current.kind == '-' || p->current.kind == '!') {
        Token t = advance(p);
        if (t.kind == '-' && p->current.kind == TK_INT && !strcmp(p->current.text, "9223372036854775808")) {
            advance(p); emit(p, OP_INT, constant(p, copy_text("-9223372036854775808", 20)), t);
        } else { unary(p); emit(p, t.kind == '-' ? OP_NEG : OP_NOT, 0, t); }
    } else primary(p);
    --p->depth;
}

static unsigned precedence(int kind) {
    switch (kind) {
        case TK_OR: return 1; case TK_AND: return 2;
        case TK_EQ: case TK_NE: return 3;
        case '<': case '>': case TK_LE: case TK_GE: return 4;
        case '+': case '-': return 5;
        case '*': case '/': case '%': return 6;
        default: return 0;
    }
}

static void binary(Parser *p, unsigned level) {
    enter_depth(p); unary(p);
    while (precedence(p->current.kind) >= level) {
        Token t = advance(p); unsigned rank = precedence(t.kind);
        if (t.kind == TK_AND || t.kind == TK_OR) {
            uint32_t jump = emit(p, t.kind == TK_AND ? OP_AND : OP_OR, 0, t);
            binary(p, rank + 1); emit(p, OP_BOOLEAN, 0, t); patch(p, jump); continue;
        }
        binary(p, rank + 1);
        KnOpcode op = OP_ADD;
        switch (t.kind) {
            case '+': op = OP_ADD; break; case '-': op = OP_SUB; break;
            case '*': op = OP_MUL; break; case '/': op = OP_DIV; break; case '%': op = OP_MOD; break;
            case TK_EQ: op = OP_EQ; break; case TK_NE: op = OP_NE; break;
            case '<': op = OP_LT; break; case '>': op = OP_GT; break;
            case TK_LE: op = OP_LE; break; case TK_GE: op = OP_GE; break;
        }
        emit(p, op, 0, t);
    }
    --p->depth;
}

static void expression(Parser *p) {
    enter_depth(p);
    if (p->current.kind == TK_NAME && p->lookahead.kind == '=') {
        Token name = advance(p); advance(p); expression(p); emit(p, OP_SET, constant(p, name.text), name);
    } else binary(p, 1);
    --p->depth;
}

static void block(Parser *p, int scoped) {
    Token start = expect(p, '{', "expected '{'");
    if (scoped) emit(p, OP_ENTER, 0, start);
    while (p->current.kind != '}' && p->current.kind != TK_END) declaration(p);
    Token end = expect(p, '}', "expected '}' after block");
    if (scoped) emit(p, OP_LEAVE, 0, end);
}

static void statement(Parser *p) {
    Token t = p->current;
    if (t.kind == '{') { block(p, 1); return; }
    if (match(p, ';')) return;
    if (match(p, TK_IF)) {
        expect(p, '(', "expected '(' after if"); expression(p); expect(p, ')', "expected ')' after condition");
        uint32_t no = emit(p, OP_JUMP_FALSE, 0, t); declaration(p);
        uint32_t end = emit(p, OP_JUMP, 0, t); patch(p, no);
        if (match(p, TK_ELSE)) declaration(p);
        patch(p, end); return;
    }
    if (match(p, TK_WHILE)) {
        uint32_t start = p->program->code_count;
        expect(p, '(', "expected '(' after while"); expression(p); expect(p, ')', "expected ')' after condition");
        uint32_t end = emit(p, OP_JUMP_FALSE, 0, t); declaration(p);
        emit(p, OP_JUMP, start, t); patch(p, end); return;
    }
    if (match(p, TK_RETURN)) {
        if (!p->functions) kn_fail(t.line, t.column, "return used outside a function");
        if (p->current.kind == ';') emit(p, OP_UNIT, 0, t); else expression(p);
        expect(p, ';', "expected ';' after return"); emit(p, OP_RETURN, 0, t); return;
    }
    expression(p); expect(p, ';', "expected ';' after expression"); emit(p, OP_POP, 0, t);
}

static void declaration(Parser *p) {
    enter_depth(p); Token t = p->current;
    int exported = match(p, TK_EXPORT);
    Token exported_name = p->lookahead;
    if (exported) {
        if (p->depth != 1) kn_fail(t.line, t.column, "export is only allowed at module top level");
        if (p->current.kind != TK_FN && p->current.kind != TK_LET && p->current.kind != TK_VAR)
            kn_fail(t.line, t.column, "export requires fn, let, or var");
        t = p->current;
    }
    if (match(p, TK_IMPORT)) {
        if (p->depth != 1) kn_fail(t.line, t.column, "import is only allowed at module top level");
        Token path = expect(p, TK_TEXT, "expected quoted module path");
        expect(p, TK_AS, "expected 'as' after module path");
        Token name = expect(p, TK_NAME, "expected module alias");
        expect(p, ';', "expected ';' after import");
        uint32_t module = import_module(p, path);
        emit(p, OP_IMPORT, module, path);
        emit(p, OP_LET, constant(p, name.text), name);
    } else if (match(p, TK_FN)) {
        Token name = expect(p, TK_NAME, "expected function name");
        if (p->program->function_count == KN_FUNCTION_LIMIT) kn_fail(t.line, t.column, "function limit exceeded");
        uint32_t index = p->program->function_count++;
        KnFunction *f = &p->program->functions[index]; f->name = constant(p, name.text);
        expect(p, '(', "expected '(' after function name");
        if (p->current.kind != ')') {
            do {
                Token param = expect(p, TK_NAME, "expected parameter name");
                if (f->arity == KN_PARAMETER_LIMIT) kn_fail(param.line, param.column, "parameter limit exceeded");
                uint32_t id = constant(p, param.text);
                for (uint32_t i = 0; i < f->arity; ++i)
                    if (f->parameters[i] == id) kn_fail(param.line, param.column, "duplicate parameter");
                f->parameters[f->arity++] = id;
            } while (match(p, ','));
        }
        expect(p, ')', "expected ')' after parameters");
        emit(p, OP_FUNCTION, index, name); uint32_t skip = emit(p, OP_JUMP, 0, t);
        f->entry = p->program->code_count;
        ++p->functions; block(p, 0); --p->functions;
        emit(p, OP_UNIT, 0, t); emit(p, OP_RETURN, 0, t); patch(p, skip);
    } else if (t.kind == TK_LET || t.kind == TK_VAR) {
        advance(p); Token name = expect(p, TK_NAME, "expected binding name");
        if (match(p, '=')) expression(p); else emit(p, OP_UNIT, 0, t);
        expect(p, ';', "expected ';' after binding");
        emit(p, t.kind == TK_LET ? OP_LET : OP_VAR, constant(p, name.text), name);
    } else statement(p);
    if (exported) emit(p, OP_EXPORT, constant(p, exported_name.text), exported_name);
    --p->depth;
}

/* Resolve existing files before graph lookup so equivalent paths share a module. */
static char *canonical_path(const char *path, Token location) {
#ifdef _WIN32
    char *resolved = _fullpath(NULL, path, 0);
#else
    char *resolved = realpath(path, NULL);
#endif
    if (!resolved) kn_fail(location.line, location.column, "cannot resolve module '%s': %s", path, strerror(errno));
    char *result = copy_text(resolved, strlen(resolved));
    free(resolved);
    return result;
}

static void compile_module(Parser *p, const char *source) {
    p->cursor = source; p->line = 1; p->column = 1;
    p->program->modules[p->module].entry = p->program->code_count;
    p->graph->state[p->module] = 1;
    p->current = scan(p); p->lookahead = scan(p);
    while (p->current.kind != TK_END) declaration(p);
    emit(p, OP_HALT, 0, p->current);
    p->graph->state[p->module] = 2;
}

static uint32_t import_module(Parser *p, Token path) {
    size_t length = strlen(path.text);
    if (length < 4 || strcmp(path.text + length - 3, ".kn") || path.text[0] == '/' ||
        strchr(path.text, '\\') || strchr(path.text, ':') || strchr(path.text, '\n') || strchr(path.text, '\r'))
        kn_fail(path.line, path.column, "module path must be relative, use '/', and end in .kn");
    const char *parent = p->program->constants[p->program->modules[p->module].path];
    const char *slash = strrchr(parent, '/');
#ifdef _WIN32
    const char *backslash = strrchr(parent, '\\');
    if (backslash && (!slash || backslash > slash)) slash = backslash;
#endif
    size_t prefix = slash ? (size_t)(slash - parent) + 1 : 0;
    char *joined = kn_alloc(prefix + length + 1);
    memcpy(joined, parent, prefix); memcpy(joined + prefix, path.text, length + 1);
    char *resolved = canonical_path(joined, path);
    KnProgram *v = p->program;
    for (uint32_t i = 0; i < v->module_count; ++i) {
        if (!strcmp(v->constants[v->modules[i].path], resolved)) {
            if (p->graph->state[i] == 1) kn_fail(path.line, path.column, "cyclic import of '%s'", path.text);
            return i;
        }
    }
    if (v->module_count == KN_MODULE_LIMIT) kn_fail(path.line, path.column, "module limit exceeded");
    uint32_t index = v->module_count++;
    v->modules[index].path = constant(p, resolved);
    /* Imported bodies are stored once and skipped by their importing body. */
    uint32_t skip = emit(p, OP_JUMP, 0, path);
    Parser child = {0}; child.program = v; child.graph = p->graph; child.module = index;
    kn_path = resolved;
    compile_module(&child, kn_read_source(resolved));
    kn_path = parent;
    patch(p, skip);
    return index;
}

KnProgram *kn_compile(const char *source) {
    Parser p = {0}; ModuleGraph graph = {0};
    p.program = kn_alloc(sizeof *p.program); p.graph = &graph;
    p.program->module_count = 1;
    char *path = canonical_path(kn_path, (Token){.line = 1, .column = 1});
    p.program->modules[0].path = constant(&p, path);
    kn_path = path;
    compile_module(&p, source);
    return p.program;
}
