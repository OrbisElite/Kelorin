/*
 * KELORIN | Command-line entry point
 *
 * Purpose
 *   Checks, compiles, runs, and tests standalone source or local projects.
 *
 * Maintenance
 *   Protect existing output files and close handles before releasing the arena.
 *
 * © Orbis Elite, Inc.
 */
#include "program.h"
#include "project.h"
#include <string.h>
#include <errno.h>

static FILE *input_file, *output_file;

static void usage(FILE *stream) {
    fputs("Kelorin\n"
        "  kelorin run program.kn\n  kelorin check program.kn\n"
        "  kelorin compile program.kn -o program.kbc\n  kelorin execute program.kbc\n"
        "  kelorin init directory\n"
        "  kelorin project run|check|test directory\n"
        "  kelorin project build directory -o program.kbc\n"
        "Project commands use the selected directory as their working directory.\n", stream);
}
static void process_source(const char *source, const char *output, int run) {
    kn_path = source;
    KnProgram *p = kn_compile(kn_read_source(source));
    if (run) kn_run(p);
    else if (output) {
        output_file = fopen(output, "wbx");
        if (!output_file) kn_fail(1, 1, "output already exists or cannot be created");
        kn_save(p, output_file);
        if (fclose(output_file)) { output_file = NULL; kn_fail(1, 1, "cannot close bytecode"); }
        output_file = NULL;
    }
}
int main(int argc, char **argv) {
    volatile int status = 0;
    if (argc == 2 && !strcmp(argv[1], "--version")) {
        puts("Kelorin 0.3.0 — native bootstrap — bytecode 4"); return 0;
    }
    if (argc == 2 && !strcmp(argv[1], "--help")) { usage(stdout); return 0; }
    int project_action = argc >= 4 && !strcmp(argv[1], "project");
    int valid_project = project_action &&
        ((argc == 4 && (!strcmp(argv[2], "run") || !strcmp(argv[2], "check") || !strcmp(argv[2], "test"))) ||
         (argc == 6 && !strcmp(argv[2], "build") && !strcmp(argv[4], "-o")));
    int valid_source = (argc == 3 && (!strcmp(argv[1], "run") || !strcmp(argv[1], "check") ||
        !strcmp(argv[1], "execute") || !strcmp(argv[1], "init"))) ||
        (argc == 5 && !strcmp(argv[1], "compile") && !strcmp(argv[3], "-o"));
    if (!valid_project && !valid_source) { usage(stderr); return 2; }
    if (setjmp(kn_panic)) status = 1;
    else if (valid_project) {
        KnProject project = kn_project_open(argv[3]);
        int test = !strcmp(argv[2], "test"), run = test || !strcmp(argv[2], "run");
        char test_path[1025]; strcpy(test_path, project.test);
        process_source(test ? project.test : project.entry, argc == 6 ? argv[5] : NULL, run);
        if (!strcmp(argv[2], "check")) { kn_release(); process_source(test_path, NULL, 0); }
    } else if (!strcmp(argv[1], "init")) kn_project_init(argv[2]);
    else if (!strcmp(argv[1], "execute")) {
        kn_path = argv[2];
        input_file = fopen(argv[2], "rb");
        if (!input_file) kn_fail(1, 1, "cannot open bytecode: %s", strerror(errno));
        KnProgram *p = kn_load(input_file);
        fclose(input_file); input_file = NULL; kn_run(p);
    } else process_source(argv[2], argc == 5 ? argv[4] : NULL, !strcmp(argv[1], "run"));
    if (input_file) fclose(input_file);
    if (output_file) fclose(output_file);
    kn_release();
    return status;
}
