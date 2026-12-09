# Performance: measure before promising

No timings have been produced for this bootstrap. Do not publish invented
speedups. The harness compares equal operations with equal allocation contracts.
`cargo bench --bench throughput` emits median/min nanoseconds per invocation,
ns/element and logical GB/s. It warms up each case, calibrates repeat count and
runs seven samples. Logical bandwidth counts assumed input/output bytes; it is
not a DRAM counter. The harness is intentionally dependency-free; Criterion,
Iai/Callgrind, perf and platform profilers can be added when justified.

## Reproduction

```sh
mkdir -p benchmark-results
rustc -Vv > benchmark-results/compiler.txt
cargo -V >> benchmark-results/compiler.txt
# Linux: record lscpu; on macOS/Windows use platform CPU and RAM tools.
lscpu > benchmark-results/cpu.txt
cargo bench --bench throughput > benchmark-results/baseline.csv
RUSTFLAGS='-C target-cpu=native' cargo bench --bench throughput > benchmark-results/native.csv
```

Cargo can print its build log on stderr; capture stderr separately if needed.
Record commit, target, flags, CPU model/features, RAM, OS, thermal/power policy,
thread count and whether running in a VM. Run repeated processes on an idle
machine; separate cold and warm data and report variance. Do not compare native
library results against generic baselines unless labeled as such.

## Benchmark matrix / acceptance goals

| Case | Baseline | Goal (not result) |
|---|---|---|
| Fused preallocated chain | one hand-written loop with same semantics | <= 1.10x median time on representative contiguous cases |
| Fused result allocation | one fused iterator collect | similar cost; show exceptions |
| Fused vs eager materialized chain | equal arithmetic, 4 passes | show reduced allocator calls and logical bytes; report actual timing |
| Explicit SIMD | portable loop with compiler auto-vectorization | choose only when measurably beneficial |
| Reduction | equal ordering/policy hand loop | no intermediate output allocations |
| Rolling sum/extrema | naive windows | linear scaling as n grows; test window-size scaling |
| Checked arithmetic | hand loop with checked arithmetic | preserve overflow and first error semantics |
| Parallel (future) | best serial backend | measure crossover/core scaling/bandwidth saturation |
| Extended numbers (future) | native library idioms | same precision/rounding; count clones and heap traffic |

Measure n = 0/1, around lane widths and thresholds, 64, 1K, 16K, 256K, 1M,
10M where memory permits; varied chain depths, operand counts, type sizes, strided
or wrapped layouts, integer overflow positions, and adversarial float values.
Include a split between allocating and preallocated APIs. Separate arithmetic
throughput from reductions with sequential dependencies. Validate correctness
before timing. Report CPU dispatch overhead for tiny inputs. Bench regressions
need dedicated runners or repeated stable baselines, not noisy shared CI gates.

## Allocation policy

For built-in pure nodes and ordinary sources:

- expression construction: zero heap allocations;
- `eval_into`, in-place scalar transform, fused `sum`: zero allocations;
- `eval`: at most one result allocation for nonempty non-ZST output;
- atomic output: one scratch allocation plus one copy;
- streams: geometric growth if output length unknown; reductions no vector;
- rolling extrema: output + O(window) deque, not O(n*window) storage.

`tests/allocations.rs` supplies a thread-local counting allocator. Validate under
both debug and release. Allocations inside custom callbacks are not controlled.

## References for evaluation and API research

- Rust stdarch: https://doc.rust-lang.org/core/arch/
- Rust CPU feature detection: https://doc.rust-lang.org/std/macro.is_x86_feature_detected.html
- Rust integer overflow APIs: https://doc.rust-lang.org/std/primitive.u128.html
- Rust float semantics: https://doc.rust-lang.org/core/primitive.f64.html
- `VecDeque::as_slices`: https://doc.rust-lang.org/std/collections/struct.VecDeque.html
- Candidate comparisons (research/benchmark, not current dependencies):
  https://docs.rs/ndarray/ , https://docs.rs/pulp/ , https://docs.rs/rayon/ ,
  https://docs.rs/num-traits/ , https://docs.rs/wide/ , https://docs.rs/faer/
