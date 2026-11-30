/* © Orbis Elite, Inc. */
#include "../preview/thumbnail.h"
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

static void little(FILE *f, uint32_t n, unsigned count) { while (count--) { fputc((int)(n & 255), f); n >>= 8; } }
static void big(FILE *f, uint32_t n) { for (int i = 3; i >= 0; --i) fputc((int)((n >> (i * 8)) & 255), f); }

int main(int argc, char **argv) {
    if (argc != 3 || (strcmp(argv[1], "ico") && strcmp(argv[1], "icns"))) return 2;
    const unsigned sizes[] = {16, 32, 64, 128, 256, 512};
    const char *tags[] = {"icp4", "icp5", "icp6", "ic07", "ic08", "ic09"};
    unsigned char *images[6] = {0}; uint32_t lengths[6] = {0};
    unsigned count = !strcmp(argv[1], "ico") ? 5 : 6;
    for (unsigned i = 0; i < count; ++i) {
        unsigned char *pixels = kn_thumbnail((const unsigned char *)"", 0, sizes[i]);
        FILE *tmp = tmpfile();
        if (!pixels || !tmp || !kn_write_png(tmp, pixels, sizes[i], sizes[i])) return 1;
        free(pixels); long n = ftell(tmp);
        if (n <= 0) return 1;
        lengths[i] = (uint32_t)n; images[i] = malloc((size_t)n);
        if (!images[i]) return 1;
        rewind(tmp); if (fread(images[i], 1, (size_t)n, tmp) != (size_t)n) return 1;
        fclose(tmp);
    }
    FILE *out = fopen(argv[2], "wbx"); if (!out) return 1;
    if (count == 5) {
        little(out, 0, 2); little(out, 1, 2); little(out, count, 2);
        uint32_t offset = 6 + count * 16;
        for (unsigned i = 0; i < count; ++i) {
            little(out, sizes[i] == 256 ? 0 : sizes[i], 1); little(out, sizes[i] == 256 ? 0 : sizes[i], 1);
            little(out, 0, 2); little(out, 1, 2); little(out, 32, 2);
            little(out, lengths[i], 4); little(out, offset, 4); offset += lengths[i];
        }
        for (unsigned i = 0; i < count; ++i) fwrite(images[i], 1, lengths[i], out);
    } else {
        uint32_t length = 8;
        for (unsigned i = 0; i < count; ++i) length += 8 + lengths[i];
        fwrite("icns", 1, 4, out); big(out, length);
        for (unsigned i = 0; i < count; ++i) { fwrite(tags[i], 1, 4, out); big(out, lengths[i] + 8); fwrite(images[i], 1, lengths[i], out); }
    }
    int bad = ferror(out); if (fclose(out)) bad = 1;
    for (unsigned i = 0; i < count; ++i) free(images[i]);
    return bad ? 1 : 0;
}
