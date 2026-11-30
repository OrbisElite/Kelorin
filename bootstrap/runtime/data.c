/*
 * KELORIN | Collections and text operations
 *
 * Purpose
 *   Implements bounded lists, insertion-ordered text-key maps, and UTF-8 utilities.
 *
 * Maintenance
 *   Validate types before reading payloads. Keep scalar indices distinct from
 *   byte offsets. Arena allocations remain live until the program terminates.
 *
 * © Orbis Elite, Inc.
 */
#include "value.h"
#include <string.h>

struct KnList { size_t count, capacity; Value *values; };
typedef struct MapEntry {
    const char *key;
    Value value;
    uint64_t hash;
    struct MapEntry *bucket_next, *previous, *next;
} MapEntry;
struct KnMap {
    size_t count, capacity;
    MapEntry **buckets, *first, *last;
};

const char *const kn_data_names[KN_DATA_FUNCTION_COUNT] = {
    "list_append", "list_pop", "list_set", "map", "map_set", "map_get",
    "map_has", "map_remove", "map_keys", "text_slice", "text_contains",
    "text_split", "text_join"
};
static const unsigned arities[KN_DATA_FUNCTION_COUNT] = {2, 1, 3, 0, 3, 2, 2, 2, 1, 3, 2, 2, 2};
typedef struct { uint32_t line, column; } Location;
static _Noreturn void fail(Location at, const char *message) { kn_fail(at.line, at.column, "%s", message); }
static Value text_copy(const char *text, size_t size, Location at) {
    if (size > KN_TEXT_LIMIT) fail(at, "string length limit exceeded");
    char *copy = kn_alloc(size + 1);
    memcpy(copy, text, size);
    return (Value){.kind = VALUE_TEXT, .text = copy};
}
static void require(Value v, Kind kind, Location at, const char *message) {
    if (v.kind != kind) fail(at, message);
}
static size_t checked_index(Value value, size_t length, Location at) {
    require(value, VALUE_INT, at, "index must be an integer");
    if (value.integer < 0 || (uint64_t)value.integer >= length) fail(at, "index out of bounds");
    return (size_t)value.integer;
}
static void list_reserve(KnList *list, size_t count, Location at) {
    if (count > KN_COLLECTION_LIMIT) fail(at, "collection size limit exceeded");
    if (count <= list->capacity) return;
    size_t capacity = list->capacity ? list->capacity : 8;
    while (capacity < count) capacity *= 2;
    Value *values = kn_alloc(capacity * sizeof *values);
    if (list->count) memcpy(values, list->values, list->count * sizeof *values);
    list->values = values; list->capacity = capacity;
}
static void append(KnList *list, Value value, Location at) {
    list_reserve(list, list->count + 1, at);
    list->values[list->count++] = value;
}
Value kn_list_create(const Value *values, uint32_t count, uint32_t line, uint32_t column) {
    KnList *list = kn_alloc(sizeof *list);
    list_reserve(list, count, (Location){line, column});
    if (count) memcpy(list->values, values, count * sizeof *values);
    list->count = count;
    return (Value){.kind = VALUE_LIST, .list = list};
}
size_t kn_collection_length(Value value) {
    return value.kind == VALUE_LIST ? value.list->count : value.map->count;
}

/* Hashing selects buckets only; exact UTF-8 bytes determine key equality. */
static uint64_t hash_key(const char *key) {
    uint64_t hash = UINT64_C(14695981039346656037);
    for (const unsigned char *p = (const unsigned char *)key; *p; ++p) {
        hash ^= *p; hash *= UINT64_C(1099511628211);
    }
    return hash;
}
static MapEntry *map_find(KnMap *map, const char *key, uint64_t hash) {
    if (!map->capacity) return NULL;
    for (MapEntry *entry = map->buckets[hash & (map->capacity - 1)]; entry; entry = entry->bucket_next)
        if (entry->hash == hash && !strcmp(entry->key, key)) return entry;
    return NULL;
}
static void map_grow(KnMap *map) {
    size_t capacity = map->capacity ? map->capacity * 2 : 16;
    MapEntry **buckets = kn_alloc(capacity * sizeof *buckets);
    for (MapEntry *entry = map->first; entry; entry = entry->next) {
        size_t index = entry->hash & (capacity - 1);
        entry->bucket_next = buckets[index]; buckets[index] = entry;
    }
    map->capacity = capacity; map->buckets = buckets;
}
static Value map_read(KnMap *map, Value key, Location at) {
    require(key, VALUE_TEXT, at, "map key must be text");
    MapEntry *entry = map_find(map, key.text, hash_key(key.text));
    if (!entry) fail(at, "map key does not exist");
    return entry->value;
}
static void map_write(KnMap *map, Value key, Value value, Location at) {
    require(key, VALUE_TEXT, at, "map key must be text");
    uint64_t hash = hash_key(key.text);
    MapEntry *entry = map_find(map, key.text, hash);
    if (entry) { entry->value = value; return; }
    if (map->count == KN_COLLECTION_LIMIT) fail(at, "collection size limit exceeded");
    if (!map->capacity || map->count >= map->capacity * 3 / 4) map_grow(map);
    entry = kn_alloc(sizeof *entry);
    size_t index = hash & (map->capacity - 1);
    *entry = (MapEntry){key.text, value, hash, map->buckets[index], map->last, NULL};
    map->buckets[index] = entry;
    if (map->last) map->last->next = entry; else map->first = entry;
    map->last = entry; ++map->count;
}
static int map_remove(KnMap *map, Value key, Location at) {
    require(key, VALUE_TEXT, at, "map key must be text");
    uint64_t hash = hash_key(key.text);
    MapEntry *entry = map_find(map, key.text, hash);
    if (!entry) return 0;
    MapEntry **link = &map->buckets[hash & (map->capacity - 1)];
    while (*link != entry) link = &(*link)->bucket_next;
    *link = entry->bucket_next;
    if (entry->previous) entry->previous->next = entry->next; else map->first = entry->next;
    if (entry->next) entry->next->previous = entry->previous; else map->last = entry->previous;
    entry->value = (Value){0}; --map->count;
    return 1;
}

/* Source/bytecode validation guarantees valid UTF-8 and forbids embedded NUL. */
static size_t scalar_count(const char *text) {
    size_t count = 0;
    for (const unsigned char *p = (const unsigned char *)text; *p; ++p)
        if ((*p & 0xc0) != 0x80) ++count;
    return count;
}
static const char *scalar_offset(const char *text, size_t index) {
    const unsigned char *p = (const unsigned char *)text;
    while (index--) {
        ++p;
        while ((*p & 0xc0) == 0x80) ++p;
    }
    return (const char *)p;
}
Value kn_index(Value value, Value index, uint32_t line, uint32_t column) {
    Location at = {line, column};
    if (value.kind == VALUE_BYTES) return kn_bytes_index(value, index, line, column);
    if (value.kind == VALUE_LIST) return value.list->values[checked_index(index, value.list->count, at)];
    if (value.kind == VALUE_MAP) return map_read(value.map, index, at);
    if (value.kind == VALUE_TEXT) {
        size_t offset = checked_index(index, scalar_count(value.text), at);
        const char *start = scalar_offset(value.text, offset), *end = scalar_offset(start, 1);
        return text_copy(start, (size_t)(end - start), at);
    }
    fail(at, "indexing requires a list, map, or text");
    return (Value){0};
}

Value kn_data_call(uint32_t id, const Value *args, uint32_t count, uint32_t line, uint32_t column) {
    Location at = {line, column};
    if (id >= KN_DATA_FUNCTION_COUNT) fail(at, "invalid data function");
    if (count != arities[id]) kn_fail(line, column, "%s expects %u arguments, got %u", kn_data_names[id], arities[id], count);
    if (id <= KN_LIST_SET) {
        require(args[0], VALUE_LIST, at, "list operation requires a list");
        KnList *list = args[0].list;
        if (id == KN_LIST_APPEND) append(list, args[1], at);
        else if (id == KN_LIST_SET) list->values[checked_index(args[1], list->count, at)] = args[2];
        else {
            if (!list->count) fail(at, "cannot pop an empty list");
            Value result = list->values[--list->count]; list->values[list->count] = (Value){0}; return result;
        }
        return (Value){0};
    }
    if (id == KN_MAP) return (Value){.kind = VALUE_MAP, .map = kn_alloc(sizeof(KnMap))};
    if (id <= KN_MAP_KEYS) {
        require(args[0], VALUE_MAP, at, "map operation requires a map");
        KnMap *map = args[0].map;
        if (id == KN_MAP_SET) { map_write(map, args[1], args[2], at); return (Value){0}; }
        if (id == KN_MAP_GET) return map_read(map, args[1], at);
        if (id == KN_MAP_REMOVE) return (Value){.kind = VALUE_BOOL, .integer = map_remove(map, args[1], at)};
        if (id == KN_MAP_HAS) {
            require(args[1], VALUE_TEXT, at, "map key must be text");
            return (Value){.kind = VALUE_BOOL, .integer = map_find(map, args[1].text, hash_key(args[1].text)) != NULL};
        }
        Value keys = kn_list_create(NULL, 0, line, column);
        for (MapEntry *entry = map->first; entry; entry = entry->next)
            append(keys.list, (Value){.kind = VALUE_TEXT, .text = entry->key}, at);
        return keys;
    }
    if (id == KN_TEXT_JOIN) {
        require(args[0], VALUE_LIST, at, "text_join requires a list of text");
        require(args[1], VALUE_TEXT, at, "text separator must be text");
        KnList *list = args[0].list;
        size_t size = 0, separator_size = strlen(args[1].text);
        for (size_t i = 0; i < list->count; ++i) {
            require(list->values[i], VALUE_TEXT, at, "text_join requires a list of text");
            size += strlen(list->values[i].text) + (i ? separator_size : 0);
            if (size > KN_TEXT_LIMIT) fail(at, "string length limit exceeded");
        }
        char *text = kn_alloc(size + 1), *cursor = text;
        for (size_t i = 0; i < list->count; ++i) {
            if (i) { memcpy(cursor, args[1].text, separator_size); cursor += separator_size; }
            size_t n = strlen(list->values[i].text); memcpy(cursor, list->values[i].text, n); cursor += n;
        }
        return (Value){.kind = VALUE_TEXT, .text = text};
    }
    require(args[0], VALUE_TEXT, at, "text operation requires text");
    if (id == KN_TEXT_SLICE) {
        require(args[1], VALUE_INT, at, "slice bounds must be integers");
        require(args[2], VALUE_INT, at, "slice bounds must be integers");
        size_t length = scalar_count(args[0].text);
        if (args[1].integer < 0 || args[2].integer < args[1].integer || (uint64_t)args[2].integer > length)
            fail(at, "slice bounds out of range");
        const char *start = scalar_offset(args[0].text, (size_t)args[1].integer);
        const char *end = scalar_offset(args[0].text, (size_t)args[2].integer);
        return text_copy(start, (size_t)(end - start), at);
    }
    require(args[1], VALUE_TEXT, at, "text pattern must be text");
    if (id == KN_TEXT_CONTAINS) return (Value){.kind = VALUE_BOOL, .integer = strstr(args[0].text, args[1].text) != NULL};
    size_t separator_size = strlen(args[1].text);
    if (!separator_size) fail(at, "text_split separator must not be empty");
    Value result = kn_list_create(NULL, 0, line, column);
    const char *start = args[0].text, *end;
    while ((end = strstr(start, args[1].text)) != NULL) {
        append(result.list, text_copy(start, (size_t)(end - start), at), at);
        start = end + separator_size;
    }
    append(result.list, text_copy(start, strlen(start), at), at);
    return result;
}
