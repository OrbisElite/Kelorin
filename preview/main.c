/*
 * KELORIN | Portable preview entry point
 *
 * Purpose
 *   Provides command-line access to source preview exports.
 *
 * Maintenance
 *   Treat source text as input data, never as executable preview markup.
 *
 * © Orbis Elite, Inc.
 */
#include "thumbnail.h"
#include <stdlib.h>
#include <string.h>

int main(int argc, char **argv) {
    if (argc < 4 || argc > 5 || strcmp(argv[2], "-o")) {
        fputs("Usage: kelorin-preview source.kn -o thumbnail.png [size]\n       kelorin-preview source.kn -o preview.html --html\n", stderr); return 2;
    }
    int html = argc == 5 && !strcmp(argv[4], "--html");
    unsigned size = 512;
    if (argc == 5 && !html) {
        char *end; unsigned long n = strtoul(argv[4], &end, 10);
        if (*end || n < 16 || n > 1024) { fputs("Preview size must be 16 through 1024.\n", stderr); return 2; }
        size = (unsigned)n;
    }
    FILE *input = fopen(argv[1], "rb");
    if (!input) { perror(argv[1]); return 1; }
    unsigned char *source = malloc(KN_PREVIEW_LIMIT + 1u);
    if (!source) { fclose(input); return 1; }
    size_t length = fread(source, 1, KN_PREVIEW_LIMIT + 1u, input);
    int bad = ferror(input) || length > KN_PREVIEW_LIMIT;
    fclose(input);
    if (bad) { free(source); fputs("Preview input must be readable and at most 64 KiB.\n", stderr); return 1; }
    FILE *output = fopen(argv[3], "wbx");
    if (!output) { free(source); fputs("Preview output exists or cannot be created.\n", stderr); return 1; }
    int ok;
    if (html) ok = kn_write_html(output, source, length);
    else {
        unsigned char *image = kn_thumbnail(source, length, size);
        ok = image && kn_write_png(output, image, size, size);
        free(image);
    }
    free(source); if (fclose(output)) ok = 0;
    if (!ok) fputs("Preview could not be written.\n", stderr);
    return ok ? 0 : 1;
}
