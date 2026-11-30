# Kelorin Desktop Setup

© Orbis Elite, Inc.

This guide covers a local development build of the application-bundle adapter.
Its purpose is to establish native build and visible source-file acceptance on
the target desktop. It does not describe a signed public installer.

## Before starting

Extract the complete archive into a fresh directory. Open a terminal in the
extracted Kelorin folder, where README.md and Makefile are located. Keep earlier
project folders until personal changes have been compared.

The workflow targets native arm64 and x86_64 hosts with the corresponding desktop
SDK. It builds for the current architecture, not both architectures at once.
The deployment minimum is 11.0 for arm64 and 10.15 for x86_64. A selected native
development SDK, compiler, make utility, bundle tools, and signing tools are
required. The diagnostic command reports missing prerequisites without installing
them or changing the selected SDK.

```sh
sh integrations/cocoa/doctor.sh
```

If the check fails, resolve the reported prerequisite and run it again. Do not
disable system security settings or bypass a blocked application to force this
development build to load.

## Build, test, and install

```sh
sh integrations/cocoa/setup.sh
```

The setup runs these steps in order:

1. Check the native host and build tools.
2. Build and test the portable compiler and renderer.
3. Build the application and its two extensions in a temporary directory.
4. Sign and verify the application, extensions, architecture, and resources.
5. Copy and verify the bundle before publishing it into the applications folder.
6. Report installed bundle checks and available host extension listings.

Each step must succeed before the next begins. A diagnostic log is retained under
`build/reports/`. The default installation is `~/Applications/Kelorin.app`. An
existing application is preserved; the installer will stop rather than replace
it. No administrator privileges are requested, and existing default applications
are not explicitly reassigned.

The default signature is ad hoc for development. If an appropriate identity is
already configured locally, select it with `KELORIN_SIGN_IDENTITY`. This script
does not enroll an account, provision identities, notarize a release, or claim
public-distribution approval. Successful signature verification alone does not
prove that the desktop will activate an extension.

## Open the viewer

```sh
open "$HOME/Applications/Kelorin.app"
```

Select `examples/preview.kn` from the extracted project. The viewer must display
the current source icon, the KELORIN heading, and source text. It is read-only.
Use File → Open Source to select another document, Copy to copy selected text,
and Quit Kelorin to close the application.

## Verify the file manager

1. Open the project's `examples` folder in the file manager.
2. Use a large icon size. With icon previews disabled, inspect the labeled
   document icon containing KELORIN and .kn.
3. Enable icon previews and inspect the thumbnail's heading, source icon, and
   actual source lines.
4. Select `preview.kn` and open the system preview, then inspect the preview pane
   where available. Confirm Unicode text is preserved by the native text viewer.
5. Edit a copy of the source file, save it, and check that the host refreshes its
   thumbnail. Record cache behavior separately from renderer behavior.

If the file still opens in another application, use the host's Open With command
to select Kelorin for the test. A copied .kn file does not install its own handler.
Tiny icons cannot make the full name and code legible; inspect larger thumbnails
and the preview pane when assessing readability.

## Collect a diagnostic result

```sh
sh integrations/cocoa/verify.sh
```

To verify an uninstalled build explicitly:

```sh
sh integrations/cocoa/verify.sh build/desktop/Kelorin.app
```

The checks cover metadata identity, required artwork, native architecture, and
signature verification. Extension listings are diagnostic information, not proof
of activation. Complete `docs/desktop-acceptance.md` with actual device results.

When reporting a problem, include the stopped step, system version, architecture,
relevant diagnostic output, and a screenshot showing the visible result. Review
local paths in a log before sharing it. Do not describe an unobserved result as
passing.

## Recover or update

| Situation | Next action |
| --- | --- |
| A compiler or signing step failed | Read its log, resolve the reported cause, then rerun the build. Temporary bundle output is cleaned up on ordinary failure. |
| The build already exists | Preserve or move `build/desktop/Kelorin.app` before rebuilding. To install that exact existing build, run `sh integrations/cocoa/install.sh`. |
| An installed application already exists | Quit it and preserve or move the old application before installing the new build. |
| A lock remains after forced process termination | Confirm no build or installation is running. Remove only its empty `.kelorin-build.lock` or `.kelorin-install.lock` directory, then retry. |
| Bundle checks pass but previews do not appear | Open the viewer once, inspect host extension availability, and follow the host's supported extension and cache controls. Record the result as pending until visible behavior is confirmed. |
| Remove the adapter | Quit the viewer and move only the installed Kelorin.app to Trash. Keep all .kn source files. |

An alternate absolute applications directory can be selected with
`KELORIN_APPLICATIONS_DIRECTORY`. Use the same value for setup, installation, and
verification. This option is also used by the isolated workflow tests.

## Test scope

`make test-desktop` exercises orchestration with explicit SDK and signing tool
doubles. It checks failed builds, cleanup, collisions, identity/resource checks,
logs, and sequencing. It does not compile native code or validate a real
signature. Native SDK, signing, sandbox, and visible desktop acceptance still
require the target host.

## Updating an existing development installation

Quit Kelorin and close any open source preview before updating. From the current
source directory, run:

```sh
sh integrations/cocoa/update.sh
```

This command runs tests and builds before replacing the installed application.
It preserves preceding bundles and restores the previous installed application
if the installation copy fails. It does not change file-opening defaults.
After completion, open Kelorin once, then copy a source example to a new file
and inspect its thumbnail and full preview. Existing cached thumbnails may
continue to show the preceding artwork.

If the full preview reports an extension failure, reproduce it and collect
the relevant process diagnostics:

```sh
/usr/bin/log show --last 5m --style compact --predicate 'process == "KelorinPreview"'
```

Diagnostics may contain local paths; inspect them before sharing. Successful
installation is not proof of successful preview-extension execution.
