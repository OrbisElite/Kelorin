# Write your first Kelorin program

© Orbis Elite, Inc.

Offline path — no website account required.

## 1. Build the CLI

```sh
sh scripts/get-started.sh
```

Or:

```sh
make engine
./build/kelorin run examples/functions.kn
```

## 2. Colorful `.kn` in the editor

1. Command Palette → **Extensions: Install from VSIX**
2. Select [`Packages/Kelorin-Language.vsix`](../Packages/Kelorin-Language.vsix) (0.6.0+)
3. Open `library/files.kn`
4. Status bar language mode must read **Kelorin** (not Plain Text)
5. Keywords, strings, numbers, and builtins should be theme-colored

Workspace clones of this repo recommend the extension via `.vscode/extensions.json`
and associate `*.kn` → `kelorin`.

## 3. Diagnostics

With the VSIX installed and `build/kelorin` on disk:

- Setting `kelorin.executable` → absolute path to `build/kelorin`
- Setting `kelorin.lsp.enabled` → `true`

The extension starts `kelorin lsp` for open `.kn` documents.

Manual check:

```sh
./build/kelorin check path/to/program.kn
./build/kelorin lsp   # stdio language server
```

## 4. Minimal program

```kelorin
fn main() {
    print("Hello, Kelorin");
}
```

```sh
./build/kelorin run hello.kn
```

## 5. What needs a kelorinlabs.com account

Local compile/run/check/LSP: **no account**. CLI stays fully offline.

Developer dashboard and permanent Developer ID on `developers.kelorinlabs.com`,
plus Orbis Elite Control Panel, ship from the private KelorinLabs-Platform repo
after the language release gate. Language use stays free and offline.
