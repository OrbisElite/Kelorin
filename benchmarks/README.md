# Scalar Benchmark

© Orbis Elite, Inc.

## Scope

Historical evidence: these measurements predate profile-3 tagged values and
are not 0.12.0 performance results.

This local observation measures Kelorin 0.11.0 on a single scalar arithmetic
workload. `scalar.kn` sums integers 0 through 19,999, asserts the result, and
prints `199990000`. All measured modes must produce exactly that output.

One warmup precedes seven sequential samples per mode. Wall time includes
process startup and captured output. Native and bytecode build costs are excluded.
The source VM mode includes ordinary source loading and compilation. The host
is shared, with no CPU affinity, memory measurement, or scheduling isolation.

| Execution mode | Median milliseconds | Minimum | Maximum |
| --- | ---: | ---: | ---: |
| source_vm | 13.612 | 12.726 | 14.765 |
| bytecode_vm | 13.429 | 12.092 | 15.537 |
| native | 0.754 | 0.683 | 1.087 |

Raw samples and toolchain details are recorded in [results.json](results.json).
These timings are not release thresholds. The sample is too narrow to establish
general performance, cross-language superiority, memory efficiency, predictable
latency, or readiness for robotics and other real-time applications.

## Reproduce the workload

Run from the project root with new output paths:

```sh
./build/kelorin run benchmarks/scalar.kn
./build/kelorin compile benchmarks/scalar.kn -o build/scalar.kbc
./build/kelorin execute build/scalar.kbc
./build/kelorin native build benchmarks/scalar.kn -o build/scalar-native
./build/scalar-native
```

For comparable measurements, record the OS, architecture, compiler and linker
versions; verify output before timing; use the same warmup and sample counts;
and retain all samples rather than only the fastest run. Do not confuse runtime
timing with compilation throughput. Native execution uses its documented visit
budget, while VM applications run without an instruction ceiling by default.
