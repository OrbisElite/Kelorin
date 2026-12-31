# Development Status

© Orbis Elite, Inc.

## Current delivery

Compiler **0.13.0**, bytecode **4**, native value profile **3**. The 32 active
`.kn` bytecode-compiler components reproduce exact bytecode generations. The native
driver in `compiler/native/main.kn` builds from a seed and reproduces native compiler
executables without the bootstrap VM. It emits assembly from bounded relative
module graphs; system assembler/linker services remain required.

Hardening + readiness (2026-12-02): active freelist growth reclaim with green
native generations; distinct service 256 MiB tier; `KELORIN_REQUIRE_LOCK`;
atomic bytecode publish; LSP definition/references/formatting; brace-aware
`kelorin format`; hardening corpus; Linux CI workflow + `linux-verify.sh`;
checksummed packages + `sign-release.sh` + install/upgrade/rollback.
The freelist and the service tier have since been replaced by a native tracing
collector; see [native memory](docs/native-memory.md).
Portal/Control Center remains deferred until an owner tag. See
[release readiness](docs/release-readiness.md) and
[compatibility gates](docs/compatibility-gates.md).

## Verification

Current counts are in [acceptance](docs/native-acceptance.md) and
`docs/verification.json`. Execution evidence now includes Intel Mac
(macOS 12.7.6, x86_64) with the pinned toolchain 1.99.1 on 2026-11-30:
`make test`, `make test-reference`, three-generation bytecode self-compilation,
native seed build, and native application assembly parity all passed.
Linux x86-64 with Rust 1.75.0 remains prior development-host evidence.
Native desktop visual behavior remains a separate gate.

## Desktop setup work delivered

Target-host screenshots confirm a successful native build, architecture and
signature verification, installation, and application launch on x86_64 system
12.7.6 with SDK 13.1. The application displays the source example and Unicode.
The 38 conformance cases, portable preview checks, and simulation pass there.

The latest target-host feedback confirms the portrait document shape, source
excerpt, and complete KELORIN label after the thumbnail cache was refreshed.
The exterior symbol beside a live preview remains unimplemented. A resource
icon displaying correctly does not establish document association or a live
badge. The full preview extension still needs separate runtime acceptance.
This language update does not alter desktop artwork or thumbnail rendering.

The update command builds and verifies before replacing an existing application.
Previous build and application bundles are preserved. Simulation tests cover
compile failure, failed copy with restoration, and successful replacement with
a retained backup. This is orchestration coverage, not native runtime acceptance.

The native adapter now includes environment diagnosis, a sequential setup command,
temporary build and installation staging, explicit bundle verification, and
retained setup logs. Ordinary failures clean up incomplete staging folders.
Existing applications and completed builds are preserved. The viewer source adds
Open Source, Close, Copy, Select All, and Quit actions, plus reopening behavior.

`docs/desktop-setup.md` is the target-device entry point. This delivery makes the
native acceptance process executable and reviewable; it does not substitute
simulated SDK tools for a successful native build or real desktop acceptance.

The full verification record is in `docs/verification.json`. Identity sources
and their hashes are recorded in `docs/identity.json`.

## Native acceptance still required

| Target | Supplied work | Required acceptance |
| --- | --- | --- |
| Native application bundle | Updated application/source icons, labeled document icon, viewer, and preview extensions | Target SDK build, signing, installation, sandbox behavior, and actual desktop display |
| Native x64 shell | Updated document/source/application icons, viewer, preview provider, and registration scripts | Target SDK compilation, registry behavior, low-integrity loading, and visible shell results |
| MIME-based desktop | Current labeled icon, thumbnailer, and viewer | Interactive file-manager display, cache refresh, and local viewer launch |
| Editors | Syntax grammar, language configuration, and file-type metadata | Editor-specific packaging, testing, and publication |

The current development host has no target native desktop SDKs or interactive
desktop session. Those acceptance results are not marked complete. See
`docs/desktop-acceptance.md` for reproducible target-device checks.

README alignment depends on a Markdown viewer that supports its inline HTML.
The local gallery and package guide retain their standalone HTML presentation.
No native browser visual review is claimed for the guide in this update.

## Continuation checkpoint

Public repository: `https://github.com/OrbisElite/Kelorin`. Public grammar package:
`https://github.com/OrbisElite/kelorin-textmate`. Multilingual docs preview: `site/`.

Worldwide foundation delivered in-tree:

- Native tracing collector; coded diagnostics; host I/O; non-capturing functions
- Editor package **0.7.0** (`Packages/Kelorin-Language.vsix`) and files for other
  editor families — see [editor support](docs/editor-support.md)
- Five-minute start — `scripts/get-started.sh`, `docs/first-kn.md`
- Public language repo stays offline-first; **kelorinlabs.com** Control Panel,
  developers portal, and landing live only in the private KelorinLabs-Platform
  monorepo (not shipped here)

Next (language-first): Linux evidence for the native collector; richer LSP navigation; package
registry client; signed multi-host distribution; registry recognition with usage
evidence. Deploy kelorinlabs.com only after the language release gate in
`docs/release-readiness.md`. Keep suites green. See `docs/roadmap.md`.

## Architecture boundaries

The bootstrap compiler and bytecode VM are project-authored Rust. The native compiler driver and emitter are authored in `.kn`. Native adapters use
host SDKs and the implementation languages required by their APIs. The removed
reference interpreter is not included, and no Python source is shipped.

Static typing, parallel execution on several cores, a comprehensive standard library,
debugger, package registry client, full-language native compilation,
and mobile integration remain future work. No cross-language superiority benchmark,
universal tool registration, or automatic installation is claimed. Robotics and
hard real-time are not claimed until clock/lifetime/scheduling foundations are
measured in product use.

## Updating safely

Extract this archive into a fresh directory. Run `make test`, compare personal
source changes, and retain the preceding archive for recovery. Rebuild native
adapters from the current source and follow the update procedure in
`LANGUAGE_SUPPORT.md`. Installed copies and host icon caches do not update merely
because a new archive was extracted.

English remains the documentation reference language. LICENSE and NOTICE remain
extensionless. Kelorin is licensed under MIT or Apache 2.0, at the user's option.

## Document identity and editor package update

The document icon now includes a large exterior logo badge as part of its complete
artwork. Desktop build inputs reference the exported resources. The unsuccessful
in-thumbnail logo approximation was removed; live thumbnails retain source text
and the KELORIN text badge. No Finder overlay extension was introduced.

A local declarative editor package is supplied in Packages/Kelorin-Language.vsix
(version 0.7.0). Language mappings, icon contributions, editing rules, and
representative grammar patterns pass automated checks. `.kn` icons now use the
approved document artwork with the exterior Kelorin logo badge. An installed
editor executable is unavailable on this host, so interactive installation and
appearance remain unverified.

Gallery and guide previews now embed approved PNG exports. The supplied Safari
screenshot established broken image loading, not its underlying cause. Embedding
removes sibling-image loading from the preview path; SVG/PNG download links still
require the full asset directory. Target-browser confirmation remains pending.

See docs/desktop-and-editor.md for installation, host-controlled appearance, and
the distinction between complete document artwork and live code thumbnails.
