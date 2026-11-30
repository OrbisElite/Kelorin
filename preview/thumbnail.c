/*
 * KELORIN | Portable preview rendering
 *
 * Purpose
 *   Builds source previews for the portable export tools.
 *
 * Maintenance
 *   Keep rendering separate from language execution.
 *
 * © Orbis Elite, Inc.
 */
#include "thumbnail.h"
#include "icon_data.h"
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

typedef struct { unsigned char character, rows[7]; } Glyph;
/* Project-authored raster glyphs; unsupported scalars use a visible box. */
static const Glyph glyphs[] = {
    {'A',{14,17,17,31,17,17,17}}, {'B',{30,17,17,30,17,17,30}},
    {'C',{14,17,16,16,16,17,14}}, {'D',{30,17,17,17,17,17,30}},
    {'E',{31,16,16,30,16,16,31}}, {'F',{31,16,16,30,16,16,16}},
    {'G',{14,17,16,23,17,17,15}}, {'H',{17,17,17,31,17,17,17}},
    {'I',{14,4,4,4,4,4,14}}, {'J',{7,2,2,2,18,18,12}},
    {'K',{17,18,20,24,20,18,17}}, {'L',{16,16,16,16,16,16,31}},
    {'M',{17,27,21,21,17,17,17}}, {'N',{17,25,25,21,19,19,17}},
    {'O',{14,17,17,17,17,17,14}}, {'P',{30,17,17,30,16,16,16}},
    {'Q',{14,17,17,17,21,18,13}}, {'R',{30,17,17,30,20,18,17}},
    {'S',{15,16,16,14,1,1,30}}, {'T',{31,4,4,4,4,4,4}},
    {'U',{17,17,17,17,17,17,14}}, {'V',{17,17,17,17,17,10,4}},
    {'W',{17,17,17,21,21,27,17}}, {'X',{17,17,10,4,10,17,17}},
    {'Y',{17,17,10,4,4,4,4}}, {'Z',{31,1,2,4,8,16,31}},
    {'a',{0,0,14,1,15,17,15}}, {'b',{16,16,30,17,17,17,30}},
    {'c',{0,0,14,17,16,17,14}}, {'d',{1,1,15,17,17,17,15}},
    {'e',{0,0,14,17,31,16,14}}, {'f',{6,9,8,28,8,8,8}},
    {'g',{0,0,15,17,15,1,14}}, {'h',{16,16,30,17,17,17,17}},
    {'i',{4,0,12,4,4,4,14}}, {'j',{2,0,6,2,2,18,12}},
    {'k',{16,16,18,20,24,20,18}}, {'l',{12,4,4,4,4,4,14}},
    {'m',{0,0,26,21,21,21,21}}, {'n',{0,0,30,17,17,17,17}},
    {'o',{0,0,14,17,17,17,14}}, {'p',{0,0,30,17,30,16,16}},
    {'q',{0,0,15,17,15,1,1}}, {'r',{0,0,22,25,16,16,16}},
    {'s',{0,0,15,16,14,1,30}}, {'t',{8,8,28,8,8,9,6}},
    {'u',{0,0,17,17,17,19,13}}, {'v',{0,0,17,17,17,10,4}},
    {'w',{0,0,17,17,21,21,10}}, {'x',{0,0,17,10,4,10,17}},
    {'y',{0,0,17,17,15,1,14}}, {'z',{0,0,31,2,4,8,31}},
    {'0',{14,17,19,21,25,17,14}}, {'1',{4,12,4,4,4,4,14}},
    {'2',{14,17,1,2,4,8,31}}, {'3',{30,1,1,14,1,1,30}},
    {'4',{2,6,10,18,31,2,2}}, {'5',{31,16,16,30,1,1,30}},
    {'6',{14,16,16,30,17,17,14}}, {'7',{31,1,2,4,8,8,8}},
    {'8',{14,17,17,14,17,17,14}}, {'9',{14,17,17,15,1,1,14}},
    {' ',{0}}, {'.',{0,0,0,0,0,12,12}}, {',',{0,0,0,0,4,4,8}},
    {':',{0,12,12,0,12,12,0}}, {';',{0,12,12,0,4,4,8}},
    {'(',{2,4,8,8,8,4,2}}, {')',{8,4,2,2,2,4,8}},
    {'[',{14,8,8,8,8,8,14}}, {']',{14,2,2,2,2,2,14}},
    {'{',{3,4,4,8,4,4,3}}, {'}',{24,4,4,2,4,4,24}},
    {'+',{0,4,4,31,4,4,0}}, {'-',{0,0,0,31,0,0,0}},
    {'*',{0,21,14,31,14,21,0}}, {'/',{1,1,2,4,8,16,16}},
    {'%',{25,25,2,4,8,19,19}}, {'=',{0,0,31,0,31,0,0}},
    {'!',{4,4,4,4,4,0,4}}, {'<',{2,4,8,16,8,4,2}},
    {'>',{8,4,2,1,2,4,8}}, {'&',{12,18,20,8,21,18,13}},
    {'|',{4,4,4,4,4,4,4}}, {'_', {0,0,0,0,0,0,31}},
    {'"',{10,10,10,0,0,0,0}}, {'\'',{4,4,8,0,0,0,0}},
    {'\\',{16,16,8,4,2,1,1}}, {'#',{10,31,10,10,31,10,0}},
    {'?',{14,17,1,2,4,0,4}}, {'@',{14,17,23,21,23,16,14}},
    {'$',{4,15,20,14,5,30,4}}, {'^',{4,10,17,0,0,0,0}},
    {'`',{8,4,2,0,0,0,0}}, {'~',{0,0,9,22,0,0,0}},
    {169,{14,17,23,21,23,17,14}}
};

static void pixel(unsigned char *image, unsigned x, unsigned y, uint32_t color) {
    if (x >= 512 || y >= 512) return;
    unsigned char *p = image + (y * 512 + x) * 4;
    p[0] = (unsigned char)(color >> 16); p[1] = (unsigned char)(color >> 8);
    p[2] = (unsigned char)color; p[3] = 255;
}
static void rectangle(unsigned char *image, unsigned x, unsigned y, unsigned w, unsigned h, uint32_t color) {
    for (unsigned j = y; j < y + h; ++j) for (unsigned i = x; i < x + w; ++i) pixel(image, i, j, color);
}
static void glyph(unsigned char *image, unsigned x, unsigned y, unsigned char c, unsigned scale, uint32_t color) {
    static const unsigned char missing[7] = {31,17,17,17,17,17,31};
    const unsigned char *rows = missing;
    for (unsigned i = 0; i < sizeof glyphs / sizeof *glyphs; ++i) if (glyphs[i].character == c) { rows = glyphs[i].rows; break; }
    for (unsigned j = 0; j < 7; ++j) for (unsigned i = 0; i < 5; ++i)
        if (rows[j] & (1u << (4 - i))) rectangle(image, x + i * scale, y + j * scale, scale, scale, color);
}
static void text(unsigned char *image, unsigned x, unsigned y, const char *s, unsigned scale, uint32_t color) {
    for (; *s; ++s, x += 6 * scale) glyph(image, x, y, (unsigned char)*s, scale, color);
}

/* Composite an approved RGBA export without changing its proportions. */
static void artwork(unsigned char *image, unsigned left, unsigned top,
                    const unsigned char *rgba, unsigned width, unsigned height) {
    for (unsigned y = 0; y < height && top + y < 512; ++y)
        for (unsigned x = 0; x < width && left + x < 512; ++x) {
            const unsigned char *p = rgba + ((size_t)y * width + x) * 4;
            unsigned char *d = image + ((top + y) * 512 + left + x) * 4;
            for (unsigned k = 0; k < 3; ++k)
                d[k] = (unsigned char)((p[k] * p[3] + d[k] * (255 - p[3])) / 255);
        }
}

unsigned char *kn_thumbnail(const unsigned char *source, size_t length, unsigned size) {
    if (!source || length > KN_PREVIEW_LIMIT || size < 16 || size > 1024) return NULL;
    unsigned char *image = calloc(512u * 512u, 4), *result = calloc((size_t)size * size, 4);
    if (!image || !result) { free(image); free(result); return NULL; }
    /* Page inset leaves a transparent margin for the exterior lower-right badge. */
    rectangle(image, 32, 24, 400, 440, 0xF7F8FA);
    rectangle(image, 32, 24, 400, 8, 0xFF4D00);
    artwork(image, 48, 48, kn_wordmark, KN_WORDMARK_WIDTH, KN_WORDMARK_HEIGHT);
    rectangle(image, 48, 120, 368, 2, 0xD7DCE2);
    unsigned row = 0, col = 0;
    for (size_t i = 0; i < length && row < 14; ++i) {
        unsigned char c = source[i];
        if (c == '\n') { ++row; col = 0; continue; }
        if (c == '\r') continue;
        if (c == '\t') { col = (col / 4 + 1) * 4; continue; }
        if ((c & 0xc0) == 0x80) continue;
        if (c == 0xc2 && i + 1 < length && source[i + 1] == 0xa9) { c = 169; ++i; }
        else if (c >= 128) c = 127;
        if (col < 36) glyph(image, 48 + col * 12, 140 + row * 17, c, 2, 0x384454);
        if (col < 37) ++col;
    }
    rectangle(image, 48, 400, 368, 2, 0xD7DCE2);
    text(image, 48, 420, ".kn", 3, 0xD93800);
    text(image, 122, 423, "SOURCE FILE", 2, 0x384454);
    artwork(image, 392, 400, kn_icon, KN_ICON_WIDTH, KN_ICON_HEIGHT);
    for (unsigned y = 0; y < size; ++y) for (unsigned x = 0; x < size; ++x) {
        unsigned sx = x * 512u / size, sy = y * 512u / size;
        memcpy(result + ((size_t)y * size + x) * 4, image + (sy * 512 + sx) * 4, 4);
    }
    free(image); return result;
}

static void be32(unsigned char *p, uint32_t n) {
    p[0] = (unsigned char)(n >> 24); p[1] = (unsigned char)(n >> 16);
    p[2] = (unsigned char)(n >> 8); p[3] = (unsigned char)n;
}
static uint32_t crc_step(uint32_t crc, const unsigned char *p, size_t n) {
    for (size_t i = 0; i < n; ++i) {
        crc ^= p[i];
        for (unsigned b = 0; b < 8; ++b) crc = (crc >> 1) ^ (0xedb88320u & (0u - (crc & 1)));
    }
    return crc;
}
static int chunk(FILE *f, const char *kind, const unsigned char *data, size_t n) {
    unsigned char number[4]; be32(number, (uint32_t)n);
    if (fwrite(number, 1, 4, f) != 4 || fwrite(kind, 1, 4, f) != 4) return 0;
    if (n && fwrite(data, 1, n, f) != n) return 0;
    uint32_t crc = crc_step(crc_step(0xffffffffu, (const unsigned char *)kind, 4), data, n) ^ 0xffffffffu;
    be32(number, crc); return fwrite(number, 1, 4, f) == 4;
}

int kn_write_png(FILE *f, const unsigned char *rgba, unsigned width, unsigned height) {
    if (!f || !rgba || !width || !height || width > 1024 || height > 1024) return 0;
    size_t row = width * 4u + 1u, length = row * height;
    unsigned char *raw = malloc(length), *compressed = malloc(length + length / 65535 * 5 + 16);
    if (!raw || !compressed) { free(raw); free(compressed); return 0; }
    for (unsigned y = 0; y < height; ++y) {
        raw[y * row] = 0; memcpy(raw + y * row + 1, rgba + (size_t)y * width * 4, width * 4u);
    }
    size_t offset = 0, used = 2; compressed[0] = 0x78; compressed[1] = 1;
    while (offset < length) {
        size_t n = length - offset; if (n > 65535) n = 65535;
        compressed[used++] = offset + n == length ? 1 : 0;
        compressed[used++] = (unsigned char)n; compressed[used++] = (unsigned char)(n >> 8);
        compressed[used++] = (unsigned char)~n; compressed[used++] = (unsigned char)(~n >> 8);
        memcpy(compressed + used, raw + offset, n); used += n; offset += n;
    }
    uint32_t a = 1, b = 0;
    for (size_t i = 0; i < length; ++i) { a = (a + raw[i]) % 65521u; b = (b + a) % 65521u; }
    be32(compressed + used, b << 16 | a); used += 4;
    unsigned char header[13] = {0}; be32(header, width); be32(header + 4, height); header[8] = 8; header[9] = 6;
    int ok = fwrite("\211PNG\r\n\032\n", 1, 8, f) == 8 && chunk(f, "IHDR", header, 13) &&
             chunk(f, "IDAT", compressed, used) && chunk(f, "IEND", NULL, 0) && fflush(f) == 0;
    free(raw); free(compressed); return ok;
}

int kn_write_html(FILE *f, const unsigned char *source, size_t length) {
    if (!f || !source || length > KN_PREVIEW_LIMIT) return 0;
    fputs("<!doctype html><html lang=\"en\"><meta charset=\"utf-8\">"
          "<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">"
          "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'\">"
          "<title>Kelorin Source Preview</title><style>body{margin:0;background:#0b0d10;color:#f7f8fa;font:16px system-ui}"
          "header{display:flex;align-items:center;gap:18px;border-top:5px solid #ff4d00;padding:24px}"
          "img{width:64px;height:64px}.brand{width:min(300px,65vw);height:auto}"
          "h1{margin:0}p{color:#b9c2cb;margin:8px 0}"
          "pre{margin:0 24px 24px;padding:24px;background:#151a20;border:1px solid #313944;overflow:auto;tab-size:4;line-height:1.6}"
          "footer{padding:0 24px 24px;color:#b9c2cb}</style><header><img alt=\"Kelorin source icon\" src=\"data:image/png;base64,", f);
    for (unsigned i = 0; kn_icon_base64[i]; ++i) fputs(kn_icon_base64[i], f);
    fputs("\"><div><h1><img class=\"brand\" alt=\"KELORIN\" src=\"data:image/png;base64,", f);
    for (unsigned i = 0; kn_logo_base64[i]; ++i) fputs(kn_logo_base64[i], f);
    fputs("\"></h1><p>.kn source file · read-only preview</p></div></header><pre><code>", f);
    for (size_t i = 0; i < length; ++i) {
        unsigned char c = source[i];
        switch (c) {
            case '&': fputs("&amp;", f); break; case '<': fputs("&lt;", f); break;
            case '>': fputs("&gt;", f); break; case '"': fputs("&quot;", f); break;
            case '\'': fputs("&#39;", f); break;
            default: if (c >= 32 || c == '\n' || c == '\r' || c == '\t') fputc(c, f); else fputs("&#xfffd;", f);
        }
    }
    fputs("</code></pre><footer>© Orbis Elite, Inc.</footer></html>\n", f);
    return !ferror(f) && fflush(f) == 0;
}
