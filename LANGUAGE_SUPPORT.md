# Source Files and Desktop Integration

© Orbis Elite, Inc.

Kelorin's source extension is `.kn`, its language identifier is `kelorin`, and its
display name is KELORIN. The current flat identity masters are supplied in `Assets/`. Thumbnails
compose the official badge with the KELORIN name and actual source text; they do
not replace or redraw the approved identity.

## Delivered components

| Component | Implementation | Verification |
| --- | --- | --- |
| Native toolchain | C11 compiler and bounded bytecode runtime | Built and tested on the development host |
| Shared preview | PNG renderer and escaped local HTML viewer | Built, tested, visually inspected |
| Document icons | Multi-size ICO and ICNS packer | Built; containers and image data checked |
| MIME integration | Per-user MIME, thumbnailer, and read-only viewer launchers | Isolated installation, rendering, and recoverable removal tested |
| Application bundle | Source viewer and native preview/thumbnail extensions | Source provided; native build and acceptance pending |
| Shell extension | Stream-based COM thumbnail/preview provider and viewer | Source and registration scripts provided; native testing pending |
| Editor support | Package 0.7.0 (`Packages/Kelorin-Language.vsix`), grammar, icon themes, `kelorin lsp` client, files for [other editors](docs/editor-support.md) | Local VSIX installable; marketplace publish via `integrations/editors/publish.sh` when `VSCE_PAT` is set |

The proposed MIME label is `text/x-kelorin`; the local source type is
`org.kelorin.source`. This archive does not establish inclusion in a public
registry, editor marketplace, or every operating system.

## Preview and document artwork

```sh
make all icons
build/kelorin-preview examples/functions.kn -o build/source-preview.png 512
build/kelorin-preview examples/functions.kn -o build/source-preview.html --html
```

Output paths must not exist. PNG sizes range from 16 to 1024 pixels. The shared
thumbnail font supports printable ASCII and represents other characters with
visible boxes. HTML and native text views preserve Unicode through host text
engines. Tiny icons cannot make code and the full language name legible; use
larger icons or the preview pane for readable content.

Preview providers read at most 64 KiB. Larger or unreadable files produce a
preview failure and may fall back to a static icon. Previews never invoke the
compiler, execute programs, evaluate expressions, or fetch URLs. HTML escapes
source markup and forbids scripts and external resources. Source text can remain
in preview caches; consider this when handling confidential files.

`make icons` creates `build/KelorinDocument.ico` and `build/KelorinDocument.icns`
from `integrations/resources/kelorin-document.*`. That artwork is the canonical
document identity: paper silhouette, readable KELORIN label, and transparent
exterior logo badge at the lower right. The labeled collection under
`Assets/Source/Labeled/` remains available as gallery artwork. The developer
application icon is supplied in `Assets/Developer/`. Preview pixel data is
traced to current exports in `docs/identity.json`.

## MIME-based desktop environments

Requirements: a local C11 build toolchain, shell utilities, a shared MIME database
utility, and a file manager supporting external `.thumbnailer` providers. The
optional HTML viewer uses the desktop's local URL opener.

```sh
sh integrations/freedesktop/install.sh
sh integrations/freedesktop/uninstall.sh
```

Installation defaults to the current user's data directory. An absolute alternate
directory may be supplied as the first argument for staging. Existing integration
files are never overwritten. The installer registers MIME metadata, a document
icon, a thumbnail provider, and an optional viewer; it does not change existing
default applications. Uninstallation moves owned files into a recoverable backup
and refreshes metadata. HTML previews remain in the user's cache under `kelorin/`.

Paths containing quotes, backslashes, percent signs, dollar signs, backticks, or
line breaks are rejected by this initial installer. Spaces and Unicode names are
permitted. Actual file-manager rendering, caching, and sandbox behavior require
testing for each desktop environment. The thumbnail manager, not the renderer,
owns the shared thumbnail cache and its URI/time metadata.

## Native application bundle

The guided entry point is `sh integrations/cocoa/setup.sh`. Read
`docs/desktop-setup.md` first. `doctor.sh` checks prerequisites and `verify.sh`
checks a built or installed bundle without declaring its previews activated.

Build and install on the target system with its native SDK:

```sh
sh integrations/cocoa/build.sh
sh integrations/cocoa/install.sh
```

The bundle contains a read-only viewer, exported `.kn` type, labeled document
icon, thumbnail extension, and preview extension. Output is
`build/desktop/Kelorin.app`; installation goes to the current user's Applications
directory. Existing bundles are preserved. Open the viewer once and select it
through Open With if desired. Remove it by moving that exact bundle to Trash;
source files are unaffected.

The default development signature is ad hoc. `KELORIN_SIGN_IDENTITY` can select a
locally configured identity. Public distribution requires the steward's own
signing/notarization workflow and native testing. No public release signature,
notarization, or successful native build is claimed here. Do not disable system
security to force an unverified bundle to load.

## Native shell integration

Use a native 64-bit SDK developer command prompt:

```text
integrations\win32\build.cmd
```

This builds `kelorin.exe`, `KelorinViewer.exe`, `KelorinSource.dll`, and document
artwork under `build/desktop-win32/`. Explicit per-user registration is available
from a native 64-bit shell:

```powershell
& .\integrations\win32\register.ps1 -Action Register
& .\integrations\win32\register.ps1 -Action Unregister
```

Registration refuses existing project keys or `.kn` preview handlers. It offers
the viewer through Open With without rewriting protected default-app choices.
It never registers the compiler as a file-opening action. Do not move the build
directory while it is registered; an alternate fixed artifact directory may be
passed explicitly. Unregistration removes owned keys but retains executable files.
If you selected this viewer as the default, choose another application before
removing it. Respect organizational script and extension policies; do not bypass
them to install this development build.

The shell extension uses stream initialization and a read-only preview pane. This
package targets native x64 only; other architectures need separate builds and
validation. Registration, low-integrity loading, Unicode layout, and shell cache
refresh remain native acceptance-test requirements.

## Editor and ecosystem integration

`integrations/language.json`, `integrations/editors/`, and `integrations/lsp/`
hold metadata, syntax grammar, and a language-service contract. They are not
editor-specific packages or a language-server executable. Operating-system
namespaces and API identifiers remain intact for compatibility; they are
technical dependencies, not endorsements or project branding.

No extension can force every file manager, mobile device, browser, or editor to
show the same icon and preview. Installation, platform support, user settings,
security policy, file size, and cache state determine the result. The goal is
tested integration per supported platform, not an unsupported universal claim.

## Updating an existing installation

The current archive replaces the earlier artwork with the flat identity in
`Assets/`. Existing installed copies do not update merely by extracting a new
archive. Preserve personal source changes and remove the previous adapter through
its own documented removal procedure before installing the current build.

For MIME integration, use the previous uninstaller, then run the current installer.
For the native application bundle, remove the previous bundle before installing
the newly built one. For native shell integration, unregister the previous fixed
artifact directory before registering the replacement. Reopen the host viewer
and use its supported cache refresh process when necessary. Never delete source
files to refresh icons. Record target-device results in
`docs/desktop-acceptance.md`.
