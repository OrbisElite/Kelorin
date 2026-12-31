# Compatibility Gates

© Orbis Elite, Inc.

Language and toolchain changes must keep these gates green before a public claim
of readiness.

| Gate | Command / artifact | Required result |
| --- | --- | --- |
| Identity | `kelorin identity --json` | Matches Cargo.toml / docs (0.13.0 / bytecode 4 / native 3) |
| Mac suite | `make test` on Intel Mac (rustc 1.101.0) | Exit 0 |
| Linux suite | `.github/workflows/linux-verify.yml` or `scripts/linux-verify.sh` | Exit 0 on ubuntu x86-64 / rustc 1.75.0 |
| Native generations | `tests/native-generations.sh` | 15 checks, exact 3-gen identity |
| Memory | `tests/native-collector.sh` + `native-memory.sh` + `native-lifetime.sh` + `native-reuse.sh` + `native-service-profile.sh` | Stress output equals the VM; bounded peak size; limits by profile |
| Integrity | `tests/lock-integrity.sh` + `packages.sh` + `publish-recovery.sh` | Fail-closed lock, local mirror install, atomic publish |
| Tooling | `tests/lsp.sh` + `navigate.sh` + `format.sh` | Diagnostics, definition, references, format |
| Corpus | `tests/hardening-corpus.sh` | Multi-module project check/test/run |
| Distro | `scripts/package-*.sh` + `install-verify.sh` + `sign-release.sh` | Checksummed artifacts; optional real signature |

Portal / Control Center work stays out of this public language tree until these
gates are evidenced and an owner tag is cut.
