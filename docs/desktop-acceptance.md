# Desktop Integration Acceptance

© Orbis Elite, Inc.

Record the target system, architecture, SDK, build identity, and file-manager
version. Source availability, build success, installation success, and visible
desktop behavior are distinct results. Verify each result on that target.

## Identity and recognition

- Build from a fresh extraction; check every resource against the current Assets.
- Install the adapter for a test user using LANGUAGE_SUPPORT.md.
- Create a .kn file and inspect its reported type and application offering.
- With thumbnails disabled, verify the labeled KELORIN and .kn document icon at
  a sufficiently large size.
- With thumbnails enabled, verify the current source icon, KELORIN wordmark or
  heading, and actual source lines.
- Open the preview pane and read-only viewer. Test Unicode, long lines, empty
  files, and files without a trailing newline.
- Check light and dark appearances for readable labels and unclipped artwork.

## Preview behavior

- Preview source containing an endless loop; it must never execute.
- Confirm that markup-like source remains inert text in HTML previews.
- Verify the 64 KiB limit and failure behavior for unreadable files.
- Edit and rename a file and check host thumbnail refresh. Record stale caches
  separately from rendering failures.

## Registration and removal

- Confirm installation preserves default applications and unrelated files.
- Verify the viewer through the host's application-selection interface.
- Remove the adapter; retain source files and unrelated registrations.
- Reinstall and record any required host cache refresh.

## Target-device evidence

| Field | Status |
| --- | --- |
| System, architecture, and SDK | Pending native acceptance |
| Build and signing identity | Pending native acceptance |
| Icon and thumbnail screenshots | Pending native acceptance |
| Unicode and preview behavior | Pending native acceptance |
| Registration and removal | Pending native acceptance |

Portable verification is recorded separately in DEVELOPMENT_STATUS.md and
verification.json. This checklist is not a completed native acceptance record.
