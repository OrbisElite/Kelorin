/*
 * KELORIN | Results, bytes, and file access
 *
 * Purpose
 *   Provides explicit recoverable operation results and bounded file transfers.
 *
 * Maintenance
 *   Allocate before acquiring file handles; close every handle before returning.
 *   Writes create new files exclusively and never truncate an existing path.
 *
 * © Orbis Elite, Inc.
 */
#ifndef _WIN32
#define _POSIX_C_SOURCE 200809L
#endif
#include "value.h"
#include <string.h>
#include <errno.h>
#include <sys/stat.h>
#include <fcntl.h>
#ifdef _WIN32
#include <io.h>
#define io_open(path) _open(path, _O_RDONLY | _O_BINARY | _O_NOINHERIT)
#define io_close _close
#define io_fdopen _fdopen
#define io_stat _stat64
#define io_fstat _fstat64
#define io_regular(mode) (((mode) & _S_IFMT) == _S_IFREG)
#else
#include <unistd.h>
#define io_open(path) open(path, O_RDONLY | O_NONBLOCK)
#define io_close close
#define io_fdopen fdopen
#define io_stat stat
#define io_fstat fstat
#define io_regular(mode) S_ISREG(mode)
#endif

struct KnBytes { size_t length; unsigned char *data; };
struct KnResult { int ok; Value value; const char *code, *message; };
const char *const kn_system_names[KN_SYSTEM_FUNCTION_COUNT] = {
    "result_ok", "result_error", "result_is_ok", "result_value", "result_code", "result_message",
    "bytes", "bytes_from_text", "bytes_to_text", "bytes_to_list", "bytes_slice",
    "file_read_bytes", "file_read_text", "file_write_bytes", "file_write_text"
};
static const unsigned arities[KN_SYSTEM_FUNCTION_COUNT] = {1,2,1,1,1,1,1,1,1,1,3,1,1,2,2};
typedef struct { uint32_t line, column; } Location;
static void require(Value value, Kind kind, Location at, const char *message) {
    if (value.kind != kind) kn_fail(at.line, at.column, "%s", message);
}
static Value result(Value value, const char *code, const char *message) {
    KnResult *r = kn_alloc(sizeof *r);
    *r = (KnResult){code == NULL, value, code, message};
    return (Value){.kind = VALUE_RESULT, .result = r};
}
static Value error(const char *code, const char *message) { return result((Value){0}, code, message); }
static Value file_error(int number) {
    switch (number) {
        case ENOENT: return error("not_found", "The file or a parent directory does not exist.");
        case EEXIST: return error("already_exists", "The destination already exists and was preserved.");
        case EACCES: case EPERM: return error("permission_denied", "The operation is not permitted.");
        case ENOTDIR: return error("invalid_path", "A parent path component is not a directory.");
        default: return error("io_error", "The file operation could not be completed.");
    }
}
static Value bytes_copy(const unsigned char *data, size_t length) {
    KnBytes *b = kn_alloc(sizeof *b);
    b->length = length; b->data = kn_alloc(length ? length : 1);
    if (length) memcpy(b->data, data, length);
    return (Value){.kind = VALUE_BYTES, .bytes = b};
}
size_t kn_bytes_length(Value value) { return value.bytes->length; }
int kn_system_equal(Value a, Value b) {
    if (a.kind == VALUE_RESULT) return a.result == b.result;
    return a.bytes->length == b.bytes->length && !memcmp(a.bytes->data, b.bytes->data, a.bytes->length);
}
Value kn_bytes_index(Value value, Value index, uint32_t line, uint32_t column) {
    Location at = {line, column};
    require(index, VALUE_INT, at, "byte index must be an integer");
    if (index.integer < 0 || (uint64_t)index.integer >= value.bytes->length)
        kn_fail(line, column, "byte index out of bounds");
    return (Value){.kind = VALUE_INT, .integer = value.bytes->data[index.integer]};
}
static Value decode(Value value) {
    KnBytes *bytes = value.bytes;
    if (bytes->length > KN_TEXT_LIMIT) return error("too_large", "Decoded text exceeds the text size limit.");
    if (!kn_valid_utf8(bytes->data, bytes->length)) return error("invalid_utf8", "Text must be valid UTF-8 without NUL bytes.");
    char *text = kn_alloc(bytes->length + 1);
    memcpy(text, bytes->data, bytes->length);
    return result((Value){.kind = VALUE_TEXT, .text = text}, NULL, NULL);
}
static Value read_file(const char *path, int as_text) {
    if (!*path) return error("invalid_path", "The file path must not be empty.");
    size_t limit = as_text ? KN_TEXT_LIMIT : KN_BYTES_LIMIT;
    struct io_stat info;
    if (io_stat(path, &info)) return file_error(errno);
    if (!io_regular(info.st_mode)) return error("not_regular", "Only regular files can be read.");
    if (info.st_size < 0 || (uint64_t)info.st_size > limit)
        return error("too_large", "The file exceeds the operation size limit.");
    size_t extent = (size_t)info.st_size;
    /* Allocate before open and recheck after open to contain path/size changes. */
    unsigned char *buffer = kn_alloc(extent + 1);
    int fd = io_open(path);
    if (fd < 0) return file_error(errno);
    if (io_fstat(fd, &info)) { int saved = errno; io_close(fd); return file_error(saved); }
    if (!io_regular(info.st_mode)) { io_close(fd); return error("not_regular", "Only regular files can be read."); }
    if (info.st_size < 0 || (uint64_t)info.st_size != extent) {
        io_close(fd); return error("io_error", "The file size changed during the read operation.");
    }
    FILE *file = io_fdopen(fd, "rb");
    if (!file) { int saved = errno; io_close(fd); return file_error(saved); }
    size_t count = fread(buffer, 1, extent + 1, file);
    int failed = ferror(file);
    if (fclose(file)) failed = 1;
    if (failed) return error("io_error", "The file could not be read completely.");
    if (count != extent) return error("io_error", "The file size changed during the read operation.");
    if (as_text) {
        if (!kn_valid_utf8(buffer, count)) return error("invalid_utf8", "Text must be valid UTF-8 without NUL bytes.");
        buffer[count] = 0;
        return result((Value){.kind = VALUE_TEXT, .text = (const char *)buffer}, NULL, NULL);
    }
    KnBytes *bytes = kn_alloc(sizeof *bytes); *bytes = (KnBytes){count, buffer};
    return result((Value){.kind = VALUE_BYTES, .bytes = bytes}, NULL, NULL);
}
static Value write_file(const char *path, const unsigned char *data, size_t length) {
    if (!*path) return error("invalid_path", "The file path must not be empty.");
    FILE *file = fopen(path, "wbx");
    if (!file) return file_error(errno);
    size_t written = fwrite(data, 1, length, file);
    int failed = written != length || ferror(file);
    if (fclose(file)) failed = 1;
    /* An incomplete newly-created file is retained; do not unlink a raced path. */
    if (failed) return error("io_error", "The write failed; a partial new file may remain.");
    return result((Value){0}, NULL, NULL);
}

Value kn_system_call(uint32_t id, const Value *args, uint32_t count, uint32_t line, uint32_t column) {
    Location at = {line, column};
    if (id >= KN_SYSTEM_FUNCTION_COUNT) kn_fail(line, column, "invalid system function");
    if (count != arities[id]) kn_fail(line, column, "%s expects %u arguments, got %u", kn_system_names[id], arities[id], count);
    if (id == KN_RESULT_OK) return result(args[0], NULL, NULL);
    if (id == KN_RESULT_ERROR) {
        require(args[0], VALUE_TEXT, at, "error code must be text");
        require(args[1], VALUE_TEXT, at, "error message must be text");
        if (!*args[0].text) kn_fail(line, column, "error code must not be empty");
        return error(args[0].text, args[1].text);
    }
    if (id <= KN_RESULT_MESSAGE) {
        require(args[0], VALUE_RESULT, at, "result operation requires a result");
        KnResult *r = args[0].result;
        if (id == KN_RESULT_IS_OK) return (Value){.kind = VALUE_BOOL, .integer = r->ok};
        if (id == KN_RESULT_VALUE) {
            if (!r->ok) kn_fail(line, column, "cannot read a success value from an error result");
            return r->value;
        }
        if (r->ok) kn_fail(line, column, "cannot read error details from a success result");
        return (Value){.kind = VALUE_TEXT, .text = id == KN_RESULT_CODE ? r->code : r->message};
    }
    if (id == KN_BYTES) {
        require(args[0], VALUE_LIST, at, "bytes requires a list of integers");
        size_t length = kn_collection_length(args[0]);
        unsigned char *data = kn_alloc(length ? length : 1);
        for (size_t i = 0; i < length; ++i) {
            Value v = kn_index(args[0], (Value){.kind = VALUE_INT, .integer = (int64_t)i}, line, column);
            if (v.kind != VALUE_INT || v.integer < 0 || v.integer > 255)
                kn_fail(line, column, "byte values must be integers from 0 through 255");
            data[i] = (unsigned char)v.integer;
        }
        KnBytes *b = kn_alloc(sizeof *b); *b = (KnBytes){length, data};
        return (Value){.kind = VALUE_BYTES, .bytes = b};
    }
    if (id == KN_BYTES_FROM_TEXT) {
        require(args[0], VALUE_TEXT, at, "bytes_from_text requires text");
        return bytes_copy((const unsigned char *)args[0].text, strlen(args[0].text));
    }
    if (id <= KN_BYTES_SLICE) {
        require(args[0], VALUE_BYTES, at, "byte operation requires bytes");
        KnBytes *b = args[0].bytes;
        if (id == KN_BYTES_TO_TEXT) return decode(args[0]);
        if (id == KN_BYTES_TO_LIST) {
            if (b->length > KN_COLLECTION_LIMIT) kn_fail(line, column, "collection size limit exceeded");
            Value *values = kn_alloc(b->length * sizeof *values);
            for (size_t i = 0; i < b->length; ++i) values[i] = (Value){.kind = VALUE_INT, .integer = b->data[i]};
            return kn_list_create(values, (uint32_t)b->length, line, column);
        }
        require(args[1], VALUE_INT, at, "byte slice bounds must be integers");
        require(args[2], VALUE_INT, at, "byte slice bounds must be integers");
        if (args[1].integer < 0 || args[2].integer < args[1].integer || (uint64_t)args[2].integer > b->length)
            kn_fail(line, column, "byte slice bounds out of range");
        return bytes_copy(b->data + args[1].integer, (size_t)(args[2].integer - args[1].integer));
    }
    require(args[0], VALUE_TEXT, at, "file path must be text");
    if (id == KN_FILE_READ_BYTES || id == KN_FILE_READ_TEXT) return read_file(args[0].text, id == KN_FILE_READ_TEXT);
    if (id == KN_FILE_WRITE_BYTES) {
        require(args[1], VALUE_BYTES, at, "file_write_bytes requires bytes");
        return write_file(args[0].text, args[1].bytes->data, args[1].bytes->length);
    }
    require(args[1], VALUE_TEXT, at, "file_write_text requires text");
    return write_file(args[0].text, (const unsigned char *)args[1].text, strlen(args[1].text));
}
