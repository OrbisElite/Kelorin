<p align="center">
  <img src="Assets/Logos/Horizontal/Png/Brand-dark/kelorin-logo-horizontal-brand-dark-1024.png" alt="KELORIN" width="640">
</p>

<h1 align="center">KELORIN</h1>

<p align="center"><em>From Logic to Execution.</em></p>

<p align="center">
  An independent, general-purpose programming language<br>
  created and stewarded by <strong>Orbis Elite, Inc.</strong>
</p>

<p align="center">
  <a href="#status">Status</a>
  ·
  <a href="#vision">Vision</a>
  ·
  <a href="#quick-start">Quick start</a>
  ·
  <a href="#capabilities">Capabilities</a>
  ·
  <a href="#self-hosting">Self-hosting</a>
  ·
  <a href="#source-identity">Identity</a>
  ·
  <a href="#documentation">Documentation</a>
  ·
  <a href="#stewardship">Stewardship</a>
</p>

<p align="center">
  <img src="Assets/Source/Labeled/Png/Brand-light-transparent/kelorin-source-labeled-brand-light-transparent-256.png" alt="KELORIN .kn source document" width="112">
</p>

---

## Status

| | |
| --- | --- |
| **Version** | 0.13.0 |
| **Bytecode** | 4 |
| **Native profile** | 3 |
| **Stage** | Development release — self-hosting in progress |
| **Steward** | Orbis Elite, Inc. |
| **Repository** | Public — [github.com/OrbisElite/Kelorin](https://github.com/OrbisElite/Kelorin) |

Kelorin does not claim production security for untrusted code, universal host
compatibility, or performance superiority without measured evidence. Scope is
proven per target with retained acceptance output.

Full status: [DEVELOPMENT_STATUS.md](DEVELOPMENT_STATUS.md) ·
[docs/release-readiness.md](docs/release-readiness.md)

---

## Vision

**Kelorin** is built for developers, organizations, educators, and software
projects worldwide. It is not bound to one internal product, one private
network, or one application framework.

The language core compiles and runs locally. No account is required for
ordinary development. Optional desktop and editor integrations remain outside
the language engine and never define Kelorin’s purpose.

| Principle | What it demands |
| --- | --- |
| **Clarity** | Defined syntax, evaluation order, diagnostics, and public contracts |
| **Safety** | Checked operations, bounded resources, and honest failure behavior |
| **Performance** | Measured workloads — never unsupported superiority claims |
| **Stability** | Versioned formats, regression suites, and explicit migration guidance |
| **Portability** | Host adapters separated from the language core |
| **Scale** | Modules, libraries, tooling, and release processes that can grow together |

High quality means coherent design, working behavior, actionable diagnostics,
maintainable source, and reproducible evidence. Complexity is justified only
when it solves a real requirement.

---

## Quick start

Prerequisites and pinned bootstrap toolchain versions:
[docs/building.md](docs/building.md)

```sh
make
./bin/kelorin run examples/functions.kn
./build/kelorin --version
make test
```

```kn
fn twice(value) {
    return value * 2;
}

fn main() {
    let answer = twice(21);
    print(answer);
}
```

Expected output:

```text
42
```

Compile once, execute saved bytecode:

```sh
./build/kelorin compile examples/functions.kn -o build/functions.kbc
./build/kelorin execute build/functions.kbc
```

The compiler refuses to overwrite an existing output path. Choose a fresh
destination for each build.

Language surface: [LANGUAGE_SPECIFICATION.md](LANGUAGE_SPECIFICATION.md)

---

## Capabilities

| Area | Delivered behavior |
| --- | --- |
| Values | Checked signed 64-bit integers, booleans, text, unit, functions, lists, maps, modules, results, bytes |
| Language | `let` / `var`, functions, closures, control flow, modules with explicit exports |
| Local projects | Offline `init`, check, run, test, and build through versioned project descriptors |
| Files & results | Bounded reads, exclusive writes, immutable bytes, structured operation results |
| Bytecode | Deterministic format-4 programs; source and saved bytecode share one runtime |
| Self-hosting | Kelorin-authored compiler core with exact multi-generation bytecode reproduction |
| Native | Bounded native emission; native compiler seed can rebuild without the bytecode VM |
| Identity | `.kn` document artwork with exterior Kelorin logo; editor package **0.7.0** |
| Host I/O | env, stdio bytes, clock/sleep, TCP, [TLS](docs/tls.md); thin `library/{env,net,files}.kn` |
| Tasks | Cooperative tasks on one thread, deadlines, cancellation, channels; see [tasks and timeouts](docs/concurrency.md) |
| Standard library | JSON, CSV, dates, encodings, paths, seeded random, HTTP and https, tasks, tests; see [reference](docs/standard-library.md) |
| Editor | Colorful grammar + optional `kelorin lsp` diagnostics via VSIX |

**Five-minute start:** `sh scripts/get-started.sh` then [docs/first-kn.md](docs/first-kn.md).

Still deliberate future work: full static typing, parallel execution on several cores, package
registry client, marketplace publication, and complete visual acceptance on every
supported desktop host. Public `kelorinlabs.com` (www / Control Panel / developers)
lives in a **private** Orbis Elite platform repository—not in this language tree.

---

## Self-hosting

Kelorin advances toward a toolchain authored in Kelorin itself.

1. **Bytecode compiler in `.kn`** — lexer, parser, IR, linker, and emitter under `compiler/selfhost/`
2. **Three matching generations** — each adjacent generation must match byte for byte
3. **Native compiler seed** — `compiler/native/main.kn` rebuilds without the bytecode VM after the seed exists

The complete compiler cannot yet compile itself fully as a native toolchain.
Host bootstrap, system assembler/linker, and OS interfaces remain required.
Honesty here is part of the product.

```sh
./build/kelorin --compiler=kelorin run examples/compiler/main.kn
./build/kelorin selfhost verify compiler/selfhost
./build/kelorin selfhost native compiler/native/main.kn -o build/kelorin-native
```

| Layer | Responsibility |
| --- | --- |
| `compiler/` host bootstrap | Trusted frontend, bytecode VM, projects, native orchestration |
| `compiler/selfhost/` | Kelorin-authored analysis and code generation |
| `compiler/native/` | Native file-compilation driver in `.kn` |
| `bootstrap/` | Preserved reference engine for optional compatibility comparisons |
| `library/` | Reusable algorithms in `.kn` |
| `preview/` | Non-executing source preview renderer |
| `integrations/` | Desktop adapters and editor metadata |
| `examples/` · `tests/` | Runnable programs and behavioral acceptance |
| `Assets/` | Approved identity, gallery, and brand guidance |

Contracts: [COMPILER_DESIGN.md](COMPILER_DESIGN.md) ·
[docs/self-hosting.md](docs/self-hosting.md) ·
[docs/native-selfhosting.md](docs/native-selfhosting.md) ·
[Kelorin_Foundation.md](Kelorin_Foundation.md)

---

## Source identity

Kelorin source uses the **`.kn`** extension. The visible language name is
**KELORIN**. Branding belongs to file presentation — never to the developer’s
source contents.

Canonical document artwork: paper silhouette, readable **KELORIN** lettering,
and a transparent exterior logo badge at the lower right
(`integrations/resources/kelorin-document.*`).

| Surface | Package |
| --- | --- |
| Editor recognition | `Packages/Kelorin-Language.vsix` — grammar, snippets, document icons; [other editors](docs/editor-support.md) |
| Desktop adapters | Application bundle, shell provider, and file-type integration |
| Brand gallery | [Gallery](Assets/Gallery/index.html) · [Package guide](Assets/Gallery/guide.html) |

Install the local editor package, open any `.kn` file, confirm language mode
**Kelorin**, and select the **Kelorin** file icon theme when a host theme would
otherwise override icons.

Guides: [LANGUAGE_SUPPORT.md](LANGUAGE_SUPPORT.md) ·
[docs/desktop-and-editor.md](docs/desktop-and-editor.md)

---

## Modules and projects

```kn
import "text.kn" as text;

fn main() {
    print(text.greeting());
}
```

```sh
./build/kelorin run examples/modules/main.kn
./build/kelorin run examples/data/main.kn
./build/kelorin run examples/library/orders.kn -- examples/library/orders.json
./build/kelorin run examples/library/report.kn -- examples/library/sales.csv
./build/kelorin project run examples/project
./build/kelorin project test examples/project
```

---

## Verification

Evidence before claims. A feature is complete only when its contract,
implementation, success and failure tests, examples, and documentation agree.

```sh
make test
make test-reference
```

Acceptance records: [docs/native-acceptance.md](docs/native-acceptance.md) ·
[docs/verification.json](docs/verification.json) ·
[docs/roadmap.md](docs/roadmap.md)

---

## Documentation

| Group | Documents |
| --- | --- |
| Language | [Specification](LANGUAGE_SPECIFICATION.md) · [Modules](docs/modules.md) · [Built-ins](docs/builtins.md) · [Checking](docs/checking.md) · [Collections](docs/collections.md) · [Standard library](docs/standard-library.md) · [Results & files](docs/results-and-files.md) · [Projects](docs/projects.md) |
| Compiler | [Design](COMPILER_DESIGN.md) · [Generations](docs/compiler-generations.md) · [Kelorin compiler](docs/kelorin-compiler.md) · [Native backend](docs/native-backend.md) · [Self-hosting](docs/self-hosting.md) |
| Engineering | [Foundation](Kelorin_Foundation.md) · [Building](docs/building.md) · [Guide](docs/engineering-guide.md) · [Release readiness](docs/release-readiness.md) · [Release notes](docs/release-notes.md) · [Status](DEVELOPMENT_STATUS.md) · [Diagnostics plan](docs/diagnostics-plan.md) · [Native lifetime plan](docs/native-lifetime-plan.md) |
| Identity | [Source support](LANGUAGE_SUPPORT.md) · [Desktop & editor](docs/desktop-and-editor.md) · [File icons](docs/file-icons.md) · [Language recognition](docs/language-recognition.md) · [Website & i18n](docs/website-and-i18n.md) · [Docs site](site/index.html) · [Gallery](Assets/Gallery/index.html) · [Brand guide](Assets/Gallery/guide.html) |

| Path | Role |
| --- | --- |
| `LICENSE` · `LICENSE-MIT` · `LICENSE-APACHE` · `NOTICE` | Dual license, license texts, and project notices |
| `Packages/` | Installable editor language package |
| `docs/` | Engineering contracts and acceptance evidence |

---

## Stewardship

**Orbis Elite, Inc.** creates and stewards Kelorin — its specification, compiler,
identity, and release direction. English is the reference language for
documentation, interfaces, diagnostics, and examples.

This repository is **public**. Language direction remains with the project
steward, Orbis Elite, Inc. The MIT grammar for `.kn` recognition is
published separately at [OrbisElite/kelorin-textmate](https://github.com/OrbisElite/kelorin-textmate).
Multilingual documentation preview: [site/index.html](site/index.html).

Kelorin is licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at
your option; [LICENSE](LICENSE) explains the choice. Programs written in Kelorin
belong to their authors. [NOTICE](NOTICE) records ownership, attribution, and
interoperability materials. The name and artwork of Kelorin stay with
Orbis Elite, Inc.

Reviewed changes should identify the problem, proposed behavior, affected
contracts, tests, compatibility impact, and provenance.

---

## Brand

Primary colors: Kelorin Ember `#FF4D00` · Deep Ember `#D93800` ·
Graphite Black `#0B0D10` · Light `#F7F8FA`.

Preserve original geometry, full wordmark, spacing, and transparency. Do not
substitute metallic treatments or alternate marks.

[Asset gallery](Assets/Gallery/index.html) ·
[Package guide](Assets/Gallery/guide.html)

---

<p align="center">
  <img src="Assets/Symbols/Png/Orange-transparent/kelorin-symbol-orange-transparent-256.png" alt="Kelorin symbol" width="72">
</p>

<p align="center">
  <strong>KELORIN</strong><br>
  <em>From Logic to Execution.</em><br>
  © Orbis Elite, Inc.
</p>
