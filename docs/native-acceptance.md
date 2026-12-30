# Native Acceptance Record

© Orbis Elite, Inc.

## Verified distribution

Distribution **0.13.0**, bytecode **4**, native value profile **3**.
Development execution: **Linux x86-64**, **Rust 1.75.0**, **2026-10-24**.
Intel Mac acceptance: **macOS 12.7.6**, **x86_64**, **Rust 1.99.1**, **2026-11-30**.
On that Mac host, `make test`, `make test-reference`, bytecode generation
verification, native seed publication, and native application assembly parity
all completed with exit status zero.

| Suite | Passed checks |
| --- | ---: |
| Native scalar and publication | 67 |
| Native modules | 24 |
| Native data | 33 |
| Native values and compiler components | 38 |
| Native saved-compiler report contracts | 7 |
| Native files and arguments | 46 |
| Native compiler generations | 15 |
| Total native checks | 230 |
| Rust unit tests | 33 |
| Bytecode compiler generation workflows | 23 |
| Compiler source/project workflows | 29 |
| Reference corpus, exact byte comparisons | 289 |

The reference suite also passes 11 explicit cross-execution programs and 11
malformed-bytecode boundary checks. Retained suites pass 47 conformance, 31 module,
70 data, 14 library, 51 result/byte/file, 22 project, 10 self-hosting, 20 semantic,
26 IR and 13 backend workloads. These counts describe named test scenarios, not
all possible program states. Native file tests contain 40 portable scenarios and
six additional Linux fault injections. Native suites explicitly skip unsupported
hosts; a SKIP is not target acceptance.

## New evidence

- Three successive native compiler rebuilds produce identical assembly and linked
  executables at fixed source paths and link settings. An independent seed rebuild
  agrees. Four application/component examples agree with VM output after the copied
  compiler source tree is moved. Linux and Mac assembly match the host emitter.
- Native files test exact/excessive limits, text/bytes, UTF-8, descriptor reuse,
  nonregular inputs, destination preservation, two concurrent writers, interrupted
  and short I/O, sync/close/link failures and cleanup failure after publication.
- Arguments test fresh snapshots, source/bytecode/native agreement, count, per-value
  size, total size and invalid UTF-8 rejection.
- Bootstrap runtime tests verify bounded transient scopes, closure capture/mutation
  and recovery after 100 failed calls followed by a successful call.
- A measured native compiler self-rebuild fits the explicit compiler profile;
  `benchmarks/native-compiler.json` records method and observed counters.

## Target and proof boundaries

Executable tests now cover Linux x86-64 and Intel Mac x86_64 for the 0.13.0
compiler, bytecode, and native profile 3 suites recorded above. Desktop, editor,
thumbnail, browser and signing behavior retain separate acceptance gates.

Generation identity establishes repeatability for the tested source/target/linker,
not correctness for all programs, full-platform independence or production readiness.
Native programs include a tracing collector ([native memory](native-memory.md)), executed so far on Intel
Mac only. Full language coverage and pause times for long-running systems remain open. No new cross-language performance or real-time guarantee is claimed.
Approved media, LICENSE, NOTICE, preview code, integrations, packages and preserved
reference sources remain byte-identical to the preceding archive.

## Reproduce

```sh
make test
make test-reference
```

Keep the complete output with OS and toolchain versions. `make test-native` runs the
native subset. Tests stage outputs in isolated temporary directories and preserve
user destinations. See [native self-hosting](native-selfhosting.md), [file contracts](native-files.md)
and [release readiness](release-readiness.md) for limitations and next gates.
