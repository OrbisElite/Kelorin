/*
 * KELORIN | Local project management
 *
 * Purpose
 *   Creates a minimal offline project and validates its versioned descriptor.
 *
 * Maintenance
 *   Refuse existing initialization destinations. Manifest paths are relative;
 *   entering a project deliberately sets the process working directory.
 *
 * © Orbis Elite, Inc.
 */
#include "program.h"
#include "project.h"
#include <string.h>
#include <errno.h>
#ifdef _WIN32
#include <direct.h>
#define project_mkdir(path) _mkdir(path)
#define project_chdir _chdir
#else
#include <sys/stat.h>
#include <unistd.h>
#define project_mkdir(path) mkdir(path, 0777)
#define project_chdir chdir
#endif

static void create_file(const char *directory, const char *name, const char *contents) {
    size_t n = strlen(directory) + strlen(name) + 2;
    char *path = kn_alloc(n);
    snprintf(path, n, "%s/%s", directory, name);
    FILE *file = fopen(path, "wbx");
    if (!file) kn_fail(1, 1, "cannot create project file '%s'; partial project may remain", name);
    size_t size = strlen(contents);
    int failed = fwrite(contents, 1, size, file) != size;
    if (fclose(file)) failed = 1;
    if (failed) kn_fail(1, 1, "cannot complete project file '%s'; partial project may remain", name);
}

void kn_project_init(const char *directory) {
    kn_path = directory;
    if (!*directory || strlen(directory) > KN_TEXT_LIMIT) kn_fail(1, 1, "invalid project directory");
    if (project_mkdir(directory)) kn_fail(1, 1, "cannot create project directory: %s; existing contents preserved", strerror(errno));
    create_file(directory, "kelorin.project",
        "# KELORIN | Local project descriptor\n"
        "# Purpose: select source entry points for an offline project.\n"
        "# © Orbis Elite, Inc.\n"
        "format = 1\nentry = main.kn\ntest = tests.kn\n");
    create_file(directory, "main.kn",
        "// KELORIN | Application entry point\n"
        "// Purpose: demonstrate an independently runnable project.\n"
        "// © Orbis Elite, Inc.\n\n"
        "export fn greeting() { return \"Hello, Kelorin!\"; }\n"
        "fn main() { print(greeting()); }\n");
    create_file(directory, "tests.kn",
        "// KELORIN | Project tests\n"
        "// Purpose: verify the application's public behavior.\n"
        "// © Orbis Elite, Inc.\n\n"
        "import \"main.kn\" as application;\n"
        "fn main() {\n    assert(application.greeting() == \"Hello, Kelorin!\");\n"
        "    print(\"Project tests passed\");\n}\n");
    puts("Created Kelorin project.");
}

static char *trim(char *text) {
    while (*text == ' ' || *text == '\t' || *text == '\r') ++text;
    size_t n = strlen(text);
    while (n && (text[n - 1] == ' ' || text[n - 1] == '\t' || text[n - 1] == '\r')) text[--n] = 0;
    return text;
}
static int relative_source(const char *path) {
    size_t length = strlen(path);
    if (length < 4 || length > 1024 || path[0] == '/' || strcmp(path + length - 3, ".kn")) return 0;
    const char *part = path;
    for (const char *p = path; ; ++p) {
        unsigned char ch = (unsigned char)*p;
        if (ch && (ch < 32 || ch == 127 || ch == '\\' || ch == ':')) return 0;
        if (!ch || ch == '/') {
            size_t count = (size_t)(p - part);
            if (!count || (count == 1 && part[0] == '.') || (count == 2 && part[0] == '.' && part[1] == '.')) return 0;
            part = p + 1;
            if (!ch) return 1;
        }
    }
}
KnProject kn_project_open(const char *directory) {
    kn_path = directory;
    if (project_chdir(directory)) kn_fail(1, 1, "cannot enter project directory: %s", strerror(errno));
    kn_path = "kelorin.project";
    char *source = kn_read_source(kn_path);
    if (strlen(source) > 4096) kn_fail(1, 1, "project descriptor exceeds 4096 bytes");
    KnProject project = {0}; int format = 0;
    uint32_t line = 0;
    char *cursor = source;
    while (*cursor) {
        ++line;
        char *end = strchr(cursor, '\n');
        if (end) *end = 0;
        char *row = trim(cursor);
        if (*row && *row != '#') {
            char *equal = strchr(row, '=');
            if (!equal) kn_fail(line, 1, "expected key = value in project descriptor");
            *equal = 0;
            char *key = trim(row), *value = trim(equal + 1);
            if (!strcmp(key, "format")) {
                if (format) kn_fail(line, 1, "duplicate project format");
                if (strcmp(value, "1")) kn_fail(line, 1, "unsupported project format");
                format = 1;
            } else if (!strcmp(key, "entry") || !strcmp(key, "test")) {
                char **slot = !strcmp(key, "entry") ? &project.entry : &project.test;
                if (*slot) kn_fail(line, 1, "duplicate project field");
                if (!relative_source(value)) kn_fail(line, 1, "project source path must be relative .kn without dot segments");
                *slot = value;
            } else kn_fail(line, 1, "unknown project field '%s'", key);
        }
        if (!end) break;
        cursor = end + 1;
    }
    if (!format || !project.entry || !project.test) kn_fail(1, 1, "project requires format, entry, and test fields");
    return project;
}
