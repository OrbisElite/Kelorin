/*
 * KELORIN | Runtime value contracts
 *
 * Purpose
 *   Shares value kinds and data-operation interfaces with the virtual machine.
 *
 * Maintenance
 *   Collections have reference identity; mutation must preserve checked bounds.
 *
 * © Orbis Elite, Inc.
 */
#ifndef KELORIN_VALUE_H
#define KELORIN_VALUE_H

#include "../compiler/program.h"

typedef struct Closure Closure;
typedef struct KnList KnList;
typedef struct KnMap KnMap;
typedef struct KnBytes KnBytes;
typedef struct KnResult KnResult;
typedef enum {
    VALUE_UNIT, VALUE_INT, VALUE_BOOL, VALUE_TEXT, VALUE_FUNCTION,
    VALUE_PRINT, VALUE_LENGTH, VALUE_TYPE, VALUE_ASSERT, VALUE_MODULE,
    VALUE_LIST, VALUE_MAP, VALUE_DATA_FUNCTION, VALUE_BYTES, VALUE_RESULT, VALUE_SYSTEM_FUNCTION
} Kind;
typedef struct {
    Kind kind;
    int64_t integer;
    const char *text;
    Closure *closure;
    KnList *list;
    KnMap *map;
    KnBytes *bytes;
    KnResult *result;
} Value;

typedef enum {
    KN_LIST_APPEND, KN_LIST_POP, KN_LIST_SET,
    KN_MAP, KN_MAP_SET, KN_MAP_GET, KN_MAP_HAS, KN_MAP_REMOVE, KN_MAP_KEYS,
    KN_TEXT_SLICE, KN_TEXT_CONTAINS, KN_TEXT_SPLIT, KN_TEXT_JOIN,
    KN_DATA_FUNCTION_COUNT
} KnDataFunction;

extern const char *const kn_data_names[KN_DATA_FUNCTION_COUNT];
size_t kn_collection_length(Value value);
Value kn_list_create(const Value *values, uint32_t count, uint32_t line, uint32_t column);
Value kn_index(Value value, Value index, uint32_t line, uint32_t column);
Value kn_data_call(uint32_t id, const Value *args, uint32_t count, uint32_t line, uint32_t column);

typedef enum {
    KN_RESULT_OK, KN_RESULT_ERROR, KN_RESULT_IS_OK, KN_RESULT_VALUE, KN_RESULT_CODE, KN_RESULT_MESSAGE,
    KN_BYTES, KN_BYTES_FROM_TEXT, KN_BYTES_TO_TEXT, KN_BYTES_TO_LIST, KN_BYTES_SLICE,
    KN_FILE_READ_BYTES, KN_FILE_READ_TEXT, KN_FILE_WRITE_BYTES, KN_FILE_WRITE_TEXT,
    KN_SYSTEM_FUNCTION_COUNT
} KnSystemFunction;
extern const char *const kn_system_names[KN_SYSTEM_FUNCTION_COUNT];
size_t kn_bytes_length(Value value);
int kn_system_equal(Value a, Value b);
Value kn_bytes_index(Value value, Value index, uint32_t line, uint32_t column);
Value kn_system_call(uint32_t id, const Value *args, uint32_t count, uint32_t line, uint32_t column);

#endif
