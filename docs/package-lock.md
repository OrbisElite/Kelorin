# Offline Package Lock Format

© Orbis Elite, Inc.

Status: offline lock and local-mirror client. No public network registry ships
in this release.

## Purpose

Record exact local dependencies for reproducible offline builds. A lockfile does
not contact a network registry. It pins paths and content digests that already
exist on disk or on an internal mirror.

## File name

`kelorin.lock` at the project root (UTF-8 JSON).

## Schema

```json
{
  "lockVersion": 1,
  "project": ".",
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
| `packages[].path` | Project-relative path to the pinned `.kn` source |
| `packages[].digest` | `sha256-` + lowercase hex of file bytes |

## Rules

1. Paths are relative to the directory that contains `kelorin.lock`. They must
   be `.kn` files, must not contain `.` or `..` segments, and must stay inside
   the project.
2. Digests are mandatory for every package entry.
3. `kelorin project check|run|test|build` verifies digests when `kelorin.lock`
   is present in the project directory; mismatch is a hard failure.
4. `kelorin project lock directory` rewrites every digest from the files already
   named in that lock. It does not download packages or add names.
5. `kelorin package verify directory` requires `kelorin.lock` and checks every
   digest.
6. `kelorin package install directory mirror` restores a missing or mismatched
   file from `mirror/<path>` only when the mirror bytes match the lock digest.
   A mismatch leaves the project file unchanged. The client does not use the
   network.

## Example

See `examples/kelorin.lock` for a checked-in illustration that pins the thin
`library/results.kn` helper. That sample path is repository-relative; a project
lock used by `kelorin package` must name paths from its own project directory.
