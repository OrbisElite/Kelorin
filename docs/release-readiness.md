# Release Readiness

© Orbis Elite, Inc.

## Distribution decision

**0.13.0 is a development distribution.** It delivers a native `.kn` compiler driver,
native file/process services and native compiler reproduction on the development
host. It is not an accepted production platform for every application domain.
Readiness is established by recorded evidence, not feature count or generation
identity alone. Kelorin remains an independent general-purpose language.

**Portal deferral:** `kelorinlabs.com` (www / Control Panel / developers) stays in
the private KelorinLabs-Platform monorepo and must not start until this language
release gate is green.

| Gate | Current evidence | Required next acceptance |
| --- | --- | --- |
| Compiler core | Bytecode and native reproduction; application parity; `kelorin identity`; hardening corpus | Broader compatibility policy across more hosts |
| Diagnostics | Spans + codes; JSON; project multi-diagnostic aggregate; import-site codes | Exhaustive import-site coverage in every frontend path |
| Memory | Tracing collectors in the VM and native output; stress and bounded-size suites on Intel Mac | The same suites on Linux; measured pause times |
| File boundary | Atomic publish; crash/recovery tests; `KELORIN_REQUIRE_LOCK` | Registry-backed lock generation |
| Toolchain | Linux 1.75.0 and Intel Mac pinned 1.99.1 acceptance | Broader host matrix and release signing identity |
| Targets | Linux and Intel Mac native execution; both assembly targets | Further architectures and backends |
| Distribution | Source + binary package scripts; checksum; install/upgrade/rollback drill | Signed binaries when Orbis Elite signing identity is configured |
| Desktop/editor | Editor package 0.7.0; Cocoa UTI adapters; hygiene formatter | Interactive icon/preview acceptance on every supported host |
| Ecosystem | LSP + format + lock verify + local mirror install; registry kit gated on usage | Network registry client; full formatter; debugger; upstream detection |
| Robotics/humanoids | Intended application domain | Hardware, timing, fault handling and system-level safety evidence |

The Rust bootstrap remains available for seed recovery and bytecode execution.
Native compilation after the seed does not require its VM, but system assemblers,
linkers, loaders and OS interfaces remain required. No universal icon registration,
performance superiority, formal correctness, real-time deadline or zero-defect claim
is made. The license is MIT or Apache 2.0, at the user's option.

## Before publication

Retain the previous working distribution. Run the complete tests and reference
corpus on each declared target, record exact OS/toolchain versions and resolve
failures. Use fresh destinations, verify package checksums, and test an independent
installation. Keep the public support matrix narrower than the tested matrix until
release ownership, vulnerability reporting, compatibility and update policies are
operational. See [building](building.md) and [acceptance](native-acceptance.md).

## Gate checklist (language rilis dunia)

- [x] `make test` green on Intel Mac (rustc 1.99.1) with hardening + navigation/format suites
- [x] Linux evidence path: `.github/workflows/linux-verify.yml` + `scripts/linux-verify.sh` (run when Docker/CI available)
- [ ] `make test-reference` green where required (record per host)
- [x] `kelorin identity --json` matches docs / Cargo.toml version (`0.13.0` / bytecode 4 / native 3)
- [x] Native collector, lifetime, storage reuse, service profile and diagnostics suites green on Intel Mac
- [x] `scripts/package-release.sh` / `package-binary.sh` / `sign-release.sh` / `install-verify.sh`
- [x] LSP definition / references / formatting active (`tests/navigate.sh`)
- [x] Editor VSIX installs and `.kn` language mode is Kelorin
- [x] No portal/Control Center work started in the public language tree
- [x] Evidence in `docs/verification.json` + [compatibility gates](compatibility-gates.md) (public tag still owner-gated)
