# Development Roadmap

© Orbis Elite, Inc.

Kelorin is an independent general-purpose language for developers worldwide.
Orbis Elite, Inc. is its creator and steward. Public language design must serve
independent projects without mandatory internal services or application coupling.
Progress is measured through capabilities, compatibility, and reproducible tests.

## Delivered checkpoint: 0.13.0

The 25-component bytecode compiler reproduces exact generations. A separate native
`.kn` driver now handles bounded source graphs, file services and native compiler
reproduction. Uncaptured bootstrap scopes release storage, immutable constants are
shared, and compiler tables avoid repeated construction. Native applications and
native compiler generations run without the VM after a seed exists.

## Next compiler work package

1. ~~Strengthen diagnostic locations, structured failure reporting, canonical build
   identities, source consistency and recovery~~ — delivered in-tree (`identity`,
   JSON diagnostics, atomic bytecode publish, lock digest verify, LSP fixes). Keep
   Linux and Intel Mac acceptance evidence current after each further contract change.
2. Native freelist hybrid + service/compiler capacity tiers are accepted; expand
   the language and standard library against measured applications and explicit
   compatibility gates. No tracing GC claim.
3. Continue editor/desktop identity polish so every `.kn` surface presents the
   approved Kelorin mark; portal work stays deferred until the language release gate.

The native compiler still emits assembly for a system assembler/linker. It does
not yet cover every VM language feature, every platform, long-running services or
a production package ecosystem. See [native self-hosting](native-selfhosting.md).

## Global ecosystem workstreams

| Workstream | Required deliverable | Acceptance evidence |
| --- | --- | --- |
| Language and library | Defined typing, errors, lifetimes, streaming, resources, networking, concurrency | Versioned specification, realistic applications, failure tests |
| Tooling | Formatter, language server, diagnostics, navigation, debugging | Shared analysis contracts and interactive client tests |
| Packages | Resolver, lock format, offline cache, integrity, registry policy | Reproducible builds, failure-safe installation and updates |
| Distribution | Supported-platform artifacts, signatures where required, upgrades and rollback | Clean-machine install, upgrade, removal, recovery |
| Desktop identity | Current transparent symbol, KELORIN document label, live source preview | Actual per-platform association, cache and preview acceptance |
| Editors and detection | Integration packages and language-detection submissions | Upstream registration and interactive acceptance; no forced statistics |
| Web and services | Runtime targets, browser interfaces, networking and deployment | Cross-target applications, lifecycle, failure and load tests |
| AI and computing | Numeric/data APIs, device interfaces, model execution where specified | Measured correctness, throughput, memory and portability |
| Robotics and humanoids | Hardware interfaces, timing, scheduling, simulation and fault handling | System-level integration, timing measurements and safety assessment |

These are targets, not facilities already delivered by the development compiler.
Each workstream needs explicit platform and scope boundaries. Broad usefulness
and performance must be established with representative applications and evidence.

## Proposed public information structure

The proposed primary domain is `kelorinlabs.com`, with `control.kelorinlabs.com`,
`developers.kelorinlabs.com`, `docs.kelorinlabs.com`, and `packages.kelorinlabs.com`
for Control Panel, developer resources, documentation, and packages. Proposed
primary paths are `/language`, `/download`, `/research`, `/ai`, `/robotics`, and
`/humanoid`. Platform application source is private (KelorinLabs-Platform); this
public language repo does not embed it. This records the intended structure; it
does not assert domain ownership, deployment, or available services.

Language, compiler, runtime, standard library, packages, and developer tools form
the core. AI, robotics, humanoid systems, and research grow through independently
specified libraries and platforms. No company's internal humanoid project defines
or restricts the general-purpose language's public architecture.

See [release readiness](release-readiness.md) for the current release gates.
