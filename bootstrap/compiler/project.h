/*
 * KELORIN | Local project interface
 *
 * Purpose
 *   Defines the versioned project descriptor and initialization boundary.
 *
 * © Orbis Elite, Inc.
 */
#ifndef KELORIN_PROJECT_H
#define KELORIN_PROJECT_H

typedef struct { char *entry, *test; } KnProject;
void kn_project_init(const char *directory);
KnProject kn_project_open(const char *directory);

#endif
