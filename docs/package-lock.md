# Offline Package Lock Format

© Orbis Elite, Inc.

Status: format only. No public registry client ships in this release.

## Purpose

Record exact local dependencies for reproducible offline builds. A lockfile does
not download packages; it pins paths and content digests that already exist on
disk or on an internal mirror.

## File name

`kelorin.lock` at the project root (UTF-8 JSON).

## Schema

```json
{
  "lockVersion": 1,
  "project": "examples/project",
  "packages": [
    {
      "name": "results",
      "version": "0.13.0",
      "path": "library/results.kn",
      "digest": "sha256-REPLACE_WITH_CONTENT_DIGEST"
    }
  ]
}
```

| Field | Meaning |
| --- | --- |
| `lockVersion` | Format major; current = `1` |
| `project` | Relative project directory or `.` |
| `packages[].name` | Logical package name |
| `packages[].version` | Declared version string |
| `packages[].path` | Repo-relative path to the pinned source |
| `packages[].digest` | `sha256-` + lowercase hex of file bytes |

## Rules

1. Paths are relative to the repository root and must stay inside the tree.
2. Digests are mandatory for every package entry.
3. Network resolution, publishing, and automatic updates remain future work.
4. `kelorin project check|run|test|build` verifies digests when `kelorin.lock`
   is present in the project directory; mismatch is a hard failure.

## Example

See `examples/kelorin.lock` for a checked-in illustration that pins the thin
`library/results.kn` helper used by sample projects.
