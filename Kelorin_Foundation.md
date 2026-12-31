# Project Foundation

© Orbis Elite, Inc.

## Purpose

Kelorin is an independent, general-purpose programming language for developers, organizations, educators, and software projects worldwide. Orbis Elite, Inc. created Kelorin and stewards its development. The language is intended to be usable through public specifications and interfaces without company accounts, corporate networks, or application-specific requirements.

## Identity

- Name: Kelorin Programming Language
- Source extension: `.kn`
- Tagline: “From Logic to Execution.”
- Principles: Clarity · Safety · Performance · Stability · Portability · Scale

The approved visual identity is governed by the current Kelorin brand guidelines.

## Independence requirements

- Local compilation, testing, and execution must not require an account, hosted service, or network connection when the toolchain and dependencies are available locally.
- Language syntax and semantics must remain general-purpose and contain no product-specific concepts or privileged product-only behavior.
- Optional integrations must use documented interfaces and must not be dependencies of the compiler, runtime, or standard library.
- The package system must support local dependencies and a documented path to alternate registries or mirrors.
- Telemetry, if ever introduced, must be optional and unnecessary for core operation.
- Project files, examples, and generated artifacts must not require private paths, credentials, or internal domains.
- Acceptance testing must include independent applications and libraries, not only internal adoption.

## Design obligations

| Principle | Required engineering evidence |
| --- | --- |
| Clarity | Defined evaluation order, conversions, scope, and diagnostics |
| Safety | Explicit memory, type, and concurrency guarantees with tests |
| Performance | Reproducible workloads and measurements |
| Stability | Versioned specification, compatibility policy, and regression suite |
| Portability | Published target support and platform test results |
| Scale | Module, dependency, and incremental-build tests |

These principles express goals. They are not claims that an experimental toolchain already meets production-grade guarantees.

## Architecture boundaries

The language specification defines observable behavior independently of one implementation. The compiler frontend handles source loading, parsing, name resolution, and semantic checks. Later compiler stages may lower and optimize programs for documented targets. The runtime supplies only services required by the language model. The standard library provides general-purpose APIs. Build and package tools operate through documented interfaces. Editor services reuse compiler analysis. A conformance suite checks behavior across implementations.

Host filesystem, process, clock, and network access should be isolated behind explicit platform interfaces. The language core must not depend on consuming applications.

## Repository map

- `LANGUAGE_SPECIFICATION.md` — current experimental language subset
- `compiler/rust/` — bootstrap frontend, bytecode runtime, and host boundaries
- `compiler/selfhost/` — self-compiling bytecode compiler core and native backend
- `preview/` — non-executing source preview renderer
- `Makefile` — native build and compiler test entry points
- `tests/` — behavior and error tests
- `examples/` — runnable language examples
- `Assets/Source/` — current `.kn` document icons and labeled desktop formats
- `integrations/` — shared file type, editor, operating system, and language server metadata; running language-server support remains unfinished
- `LICENSE` — dual license under MIT or Apache 2.0, with the texts in `LICENSE-MIT` and `LICENSE-APACHE`
- `NOTICE` — copyright and attribution notice

The repository root is the independent home for the language, its documentation, and its release lifecycle.

## Development sequence

1. Complete a coherent minimal specification and executable conformance fixtures.
2. Expand the native compiler and runtime into dependable local tools with source-aware diagnostics and edge-case coverage.
3. Decide and document modules, error handling, memory behavior, concurrency, and foreign-function boundaries before implementing them.
4. Add deterministic manifests, local dependency resolution, lockfiles, and offline builds.
5. Add formatting, language-server support, platform targets, installation packages, and release verification.
6. Implement language analysis and compiler stages in Kelorin, verify a repeatable bootstrap against the native compiler, then publish supported-platform results, compatibility rules, contribution guidance, and limitations with each release.

Each step is complete only when the specification, implementation, tests, examples, and user documentation agree.

## Stewardship

Orbis Elite, Inc. stewards the project through documented technical decisions and an open proposal process for qualified contributors. Proposals should explain general use cases, semantic effects, compatibility, safety, alternatives, maintenance cost, and tests. Internal adoption may motivate a proposal but does not define the language's purpose.

## Current status

This repository contains a default bootstrap compiler and bytecode VM, a self-compiling `.kn` bytecode compiler core, a bounded native backend, a non-executing preview renderer, integration metadata, and approved file icons. The preceding C engine is retained for optional compatibility tests. Native profile 3 supports modules, heterogeneous data, globals and native compiler components; the complete compiler cannot yet compile itself natively. This is a development toolchain. See `DEVELOPMENT_STATUS.md` for evidence and remaining work. Registry presence and universal device support require platform-specific acceptance.
