# Desktop and Editor Identity

© Orbis Elite, Inc.

Kelorin is an independent language for general-purpose development. Identity
integration recognizes the .kn extension regardless of project purpose.

## Gallery

Open Assets/Gallery/index.html from the fully extracted package. Gallery and guide
preview images are embedded PNG data, so displaying them does not require sibling
SVG files to load. Original SVG and PNG downloads remain local file links.
Keep the complete Assets directory together. Embedded preview bytes are verified;
a successful run in every browser is not claimed.

## Document icon

The document artwork has a paper silhouette, KELORIN lettering, and a large,
transparent logo badge extending beyond its lower-right edge. SVG, PNG, ICO, and
ICNS versions are in integrations/resources. These are complete icon images,
not live operating-system overlays. They do not modify source files.

The native desktop build, native x64 shell build, and MIME installer reference
these exports. The native x64 integration still needs target SDK testing.

On the native desktop, a live code thumbnail can replace the document icon.
To inspect the designed icon, turn off Show icon preview in that folder's view
options. This is a user-controlled, folder-wide preference. The installer does
not silently change it. Full source previews and the read-only viewer remain
separate; the previously reported Quick Look runtime failure is not yet verified
as resolved.

## Updating the development application

Extract the new archive into a fresh folder and retain your existing project.
Close the running Kelorin application and any full source preview.

From the new Kelorin directory, run:

```sh
sh integrations/cocoa/update.sh
```

The command tests, builds, and verifies before installation. It preserves the
previous installed application. Open the installed application once after
Update completed, then inspect a .kn file from the new folder.

## Editor package

Packages/Kelorin-Language.vsix supplies declarative language recognition,
grammar, comments and bracket rules, snippets, and file icons. Package 0.5.0
maps `.kn` to the approved document artwork with the exterior logo badge.
No background extension process or network dependency is included.

1. Run Extensions: Install from VSIX in a compatible editor.
2. Select Packages/Kelorin-Language.vsix.
3. Open a .kn file and confirm Kelorin in the language selector.
4. If the current file icon theme overrides the language icon, select
   Preferences: File Icon Theme and choose Kelorin.

The optional Kelorin file icon theme uses the labeled document icon for `.kn`
and neutral icons for other files and folders. It replaces the selected icon
theme; it does not merge every icon from a previously installed theme.

A language icon can be overridden by host preferences and file icon themes.
Other editors require adapters built for their own extension APIs.
This package is not a marketplace publication or universal registration.

## Verification boundary

Compiler and preview regression tests, 38 language cases, simulated installation
and rollback, editor declaration tests, archive checks, embedded image checks,
and document export checks run on the development host. The document artwork
was visually inspected.

Interactive editor installation, the revised desktop document icon, full
Quick Look runtime behavior, and Safari display require target-device acceptance.
Identical layout across every operating system, editor, theme, and device is
not guaranteed.

## Transparent badge refinement

The exterior badge uses only the approved orange symbol, enlarged from the
preceding export. It has no rectangular background or border. The paper and
KELORIN lettering remain part of the document artwork.

A supplied screenshot shows the artwork when inspecting the icon resource files,
but a different .kn file presentation. This does not establish successful file
association or identify the cause. After updating and opening the installed app,
disable icon previews for the test folder and inspect a .kn file. If a generic
icon remains, collect its content type and the installed bundle version before
changing registration settings.

## Gallery export controls

The gallery uses an Ember-accented size palette with keyboard navigation,
Escape dismissal, and an explicit selected state. PNG sizes apply only to PNG
exports; SVG downloads retain the original scalable vector master.

`Assets/Gallery/downloads.js` contains the exact export bytes for all 794 linked
PNG and SVG assets. The gallery creates a download Blob during the click event
and supplies the original filename. It does not open a preview tab, fetch local
files, or resize preview images. Browser download preferences and permissions
still control where the file is saved and whether a save prompt appears.

Validation: all bundled export bytes match their source files and all PNG
option labels match the actual image dimensions. Script syntax was checked.
Interactive browser testing remains pending because no browser executable is
available in the build environment.

## Missing desktop extension entries

Host feedback confirms application build 5 and `org.kelorin.source` detection,
but the thumbnail and preview extension queries return no entries. Run
`sh integrations/cocoa/register.sh` from the extracted project to explicitly
register the verified installed extensions. This preserves file contents and
file-opening defaults. A registration entry does not establish successful
thumbnail rendering; inspect Finder with Show icon preview enabled afterward.

## Portrait thumbnail correction

Build 6 changes the live thumbnail canvas from square to a 3:4 portrait
rectangle and fits it within the requested maximum size. The live thumbnail
provider now draws the approved exterior logo badge overhanging the lower-right
page edge from `KelorinBadge.icns`, while keeping the portrait page, source
excerpt, and KELORIN label. No logo is inserted into source contents.
Device visual acceptance after installation and cache refresh remains required.
