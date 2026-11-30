/*
 * KELORIN | Preview interface
 *
 * Purpose
 *   Declares the portable preview rendering contracts.
 *
 * Maintenance
 *   Keep declarations synchronized with the rendering implementation.
 *
 * © Orbis Elite, Inc.
 */
#ifndef KELORIN_THUMBNAIL_H
#define KELORIN_THUMBNAIL_H
#include <stddef.h>
#include <stdio.h>
#ifdef __cplusplus
extern "C" {
#endif

#define KN_PREVIEW_LIMIT 65536u
/* Caller owns the returned RGBA buffer. Rendering never parses or executes code. */
unsigned char *kn_thumbnail(const unsigned char *source, size_t length, unsigned size);
int kn_write_png(FILE *output, const unsigned char *rgba, unsigned width, unsigned height);
int kn_write_html(FILE *output, const unsigned char *source, size_t length);

#ifdef __cplusplus
}
#endif
#endif
