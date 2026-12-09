# BulkMath: product and engineering roadmap

Status codes: **SOURCE** = implementation written but not compiler-verified;
**PLANNED** = not implemented; **GATE** = mandatory evidence before a release.
Version numbers are indicative sequencing, not calendar commitments.

## 0. Product contract

- Provide ergonomic, typed one-dimensional bulk mathematics on Rust collections.
- Never require conversion to a proprietary collection merely to perform math.
- Prefer single-pass pointwise transformations and direct reductions; allocate
  only the requested output unless the operation fundamentally needs scratch.
- Guarantee explicit shape and numeric semantics. Optimization must not silently
  change overflow, NaN, signed-zero, accuracy or ordering behavior.
- Aim for hand-written optimized Rust parity and measurable improvements over
  multi-materialization workflows. Do not claim universal superiority over
  ndarray, iterators or raw loops. All performance claims require evidence.
- Stable Rust and portable fallback are mandatory. Low-level unsafe is isolated.
- Add optional features only when they solve measured needs. Use one crate until
  meaningful independent compilation boundaries are demonstrated.

Non-goals: a new general-purpose list, a dataframe, tensor/autograd framework,
GPU runtime, database, or full BLAS replacement. These may be optional downstream
integrations, not mandatory core dependencies.

## 1. v0.1-alpha: foundation and verification (P0)

### BM-001: repository and API foundation [SOURCE]
Cargo package, stable Rust edition/MSRV target, feature boundaries, Rust module
layout, license proposal, public prelude, error types, docs and examples.
Acceptance: `cargo metadata`, `cargo package` and rustdoc succeed; install path
dependency example works; verify name and legal clearance before publishing.

### BM-002: borrowing and collections [SOURCE]
Implement `Source` for slice, array, Vec, Box<[T]>, VecDeque and borrowed forms;
iterator adapter for generators and LinkedList; custom source trait.
Acceptance: source/result parity, wrapped deque indexing, empty/singleton,
custom implementation, no flattening/copying for indexed evaluation, no
O(n²) linked-list traversal. Document O(1) random-access contract.

### BM-003: numeric contract [SOURCE]
14 primitive types, Number/SignedNumber/FloatNumber capability traits, checked,
wrapping and saturating integer policies; IEEE float behavior, signed zero.
Acceptance: exhaustive i8/u8 binary truth tables for policies (planned test
extension), boundary-driven tests for all larger types, division/remainder by
zero and MIN/-1, identical debug/release behavior; no silent implicit casts.

### BM-004: static expression fusion [SOURCE]
Binary source/expression/scalar, unary operations, custom map, comparisons,
shape check before traversal. Sum/product/min-max/cumsum and custom fold.
Acceptance: arbitrary supported chains match one-loop reference; no expression
heap or dynamic dispatch; zero intermediate collections; shape mismatch at any
subtree rejected before writing. Validate LLVM IR/assembly for typical chains.

### BM-005: outputs and errors [SOURCE]
`eval`, `eval_into`, `eval_into_atomic`, `math_mut`; indexed errors and explicit
partial-write contract. Allocation counting tests.
Acceptance: buffer mode zero allocator calls on pure built-ins, result mode
at most one allocation for nonempty contiguous output, atomic mode preserves
output on returned errors; no mutation on shape errors; document OOM limits.

### BM-006: explicit SIMD and fallback [SOURCE]
f32/f64 add/sub/mul/div/affine, AVX and AArch64 NEON, runtime detection, scalar
fallback, forced backend API, bounds-safe tails and unaligned loads/stores.
Acceptance: differential tests on actual x86 and ARM runners; all lengths around
lane boundaries; subnormal, NaN/Inf, signed-zero tests; forced unavailable backend
returns error; sanitizers for native unsafe kernels; check code generation.
The initial 128-element threshold is provisional and must be calibrated.

### BM-007: streaming and stats [SOURCE]
Iterator scalar chains; one-pass finite Welford summary and mean; O(n) rolling
sum/mean and monotonic deque min/max for f64. Complete windows only.
Acceptance: compare against naive windows and high-precision references, empty
and invalid window handling, no hidden collecting for stream reductions;
characterize rounding drift and extreme values. Streaming output reservation
optimization and binary stream zip validation remain follow-up work.

### BM-008: evidence baseline [SOURCE / GATE]
Unit/integration, allocation, backend differential tests; dependency-free CSV
benchmark; CI for Linux/Windows/macOS/ARM, feature combinations and MSRV.
First local/CI run: format code, fix any compilation and test errors, run Miri
on scalar path, record actual commands/status/CPU/compiler versions. No release
or performance claim before all applicable checks pass. Validate docs examples,
Cargo metadata and lock/dependency behavior. Enable fmt/clippy quality gates.

## 2. v0.2: complete pointwise and reduction surface (P0/P1)

### BM-020: operation matrix [PLANNED]
- Add integer `pow`, `square`, `cube`, reciprocal for floats, `signum`, clamp
  with validated bounds, scalar-left operands, explicit `mul_add` (FMA semantics).
- Add asin/acos/atan/atan2, sinh/cosh/tanh, log2/log10/log base, exp2/expm1/log1p,
  hypot, cbrt, trunc, fract, configurable rounding and signed-zero rules.
- Add bitwise AND/OR/XOR/NOT, checked/wrapping shifts, rotates, popcount,
  leading/trailing zeros, integer gcd/lcm with explicit overflow policy.
- Add boolean masks, AND/OR/NOT, `where`/select (document short-circuit behavior),
  mask filtering, index selection, conditional replacement and finite masks.
- Make checked casts, saturating casts, exact conversions and lossy casts separate
  APIs. Mixed precision must use explicit promotion rules, never a surprise cast.
Acceptance: per-type capability table and API docs; exhaustive/edge/property
cases; no accidental double traversal; scalar domain behavior explicit.

### BM-021: reductions and scans [PLANNED]
Count, any/all, argmin/argmax with first-index ties, sum of squares, norm L1/L2/Lp,
dot, distance (Euclidean, Manhattan, Chebyshev), cosine similarity, cumulative
product/min/max, prefix scan, segmented scans. Fused multi-reduction summary
with requested fields only. Explicit same-type and widened integer accumulation.
Acceptance: avoid intermediate vectors for reductions; ties/empty/zero norm
specified; high-precision numerical reference; stable norm scaling to avoid
avoidable overflow/underflow; integer products with widening tested.

### BM-022: streaming parity and output adapters [PLANNED]
Add lazy binary streams with exact-length validation when possible; for unknown
lengths, detect mismatches without silent truncation, document consumed inputs.
Add fallible input, `size_hint`-based reservation with bounded upper assumptions,
iterator output, chunked sinks, stream statistics and all supported scalar ops.
Add collection-specific result constructors, `Box<[T]>`, fixed arrays with size
validation, segmented mutable outputs and in-place vector-vs-vector ops.
Acceptance: infinite generators work with bounded consumption, early error index,
no forced collect, no aliasing bugs, output capacity reuse tested.

## 3. v0.3: performance and execution engine (P0/P1)

### BM-030: fused backend dispatch [PLANNED]
Introduce capability-based node lowering to lane operations without a heap AST
or runtime interpreter on common static paths. Keep typed expression API.
Implement per-operation SIMD support and static scalar fallback for unsupported
nodes. Split shape planning from execution; cache CPU capability decisions, not
results. Expose explicit backend override and inspectable plan in diagnostics.
Evaluate `pulp`, `wide`, `std::arch` or a stable abstraction by codegen,
compile time, binary size, feature support and maintenance, not popularity.
Acceptance: general arithmetic chain executes a single SIMD loop and tails on
hardware where supported; force scalar/SIMD parity within documented semantics;
no per-element backend dispatch. Must prove improvement over existing generic
expression paths; if LLVM matches explicit SIMD, retain simpler path.

### BM-031: architecture matrix [PLANNED]
- x86 SSE2 baseline, AVX/AVX2, FMA only for explicit fused operation, AVX-512
  when stable/MSRV-compatible and measured beneficial.
- AArch64 NEON; ARMv7 optional, SVE/SVE2 only after stable support/portability
  review. WASM SIMD128 gated target features, scalar wasm fallback.
- Integer SIMD for 8/16/32/64 lanes with checked overflow masks preserving
  first failing logical index; i128/u128 portable fallback unless justified.
- f16/bf16 storage/conversion with optional vector acceleration; no implicit
  change to accumulation precision.
Acceptance: CI hardware execution and cross-checks; safe feature detection;
no out-of-bounds tail or alignment assumptions; report unsupported combinations.

### BM-032: memory access and cache behavior [PLANNED]
Use contiguous spans, `VecDeque::as_slices()` and two-operand segment alignment,
strided views and chunked processing; vectorizable exact-length loops; optional
reusable scratch buffers. No global pool initially. Avoid forced alignment copies.
Investigate bounds check elimination with compiler evidence before unsafe.
Acceptance: no extra allocation for wrapped deques; throughput vs contiguous
reference measured; no unbounded scratch or unneeded whole-input copies.

### BM-033: adaptive planning [PLANNED]
Choose serial, explicit SIMD or parallel based on type, operation mix, shape,
bytes touched, CPU and available threads. Build benchmark-derived thresholds by
architecture/size. Auto must not assume widest vector is always fastest. Provide
manual override, transparent fallback, and avoid repeated expensive detection.
Acceptance: threshold crossover data in artifacts; small workloads avoid overhead;
regression policy and cold/warm results. No online tuning in default hot path.

### BM-034: optional multicore [PLANNED]
Evaluate Rayon against scoped threads; use reusable pool via feature or caller
pool, contiguous nonoverlapping chunks, minimum-work threshold, avoid spawning
per call, false sharing and nested oversubscription. Reductions use fixed merge
trees in deterministic mode, checked overflow semantics preserved or fall back.
Acceptance: speedup documented across core counts and memory sizes, small inputs
remain serial, output and earliest error rules explicit, no data races.

### BM-035: code generation and performance tooling [PLANNED]
Bench profiles baseline `target-cpu` and native separately; measure assembly,
allocations, instruction count, cache misses, memory bandwidth, latency and
compile time. Compare allocation-equal Rust loop and iterator, ndarray `Zip`,
relevant vector-math crates, SIMD intrinsics; distinguish fused vs eager. Record
hardware/compiler/flags and raw sample distributions. See PERFORMANCE.md.
Acceptance: reproducible tables, no fabricated results, dedicated-runner gates;
benchmark suite includes integer policy and floating-point accuracy comparisons.

## 4. v0.4: statistical / scientific computing (P1)

### BM-040: precision modes [PLANNED]
Define IEEE default, explicit finite-only mode, reproducible reduction order,
pairwise/Kahan/Neumaier compensated sums and widened accumulation. Introduce
`Fast` only with documented opt-in error bounds and semantics; no global fast
math, reassociation or silent FMA contraction. Reproducibility across threads
is a separate guarantee from bit-identical cross-architecture transcendentals.
Acceptance: adversarial cancellation, extreme dynamic ranges, MPFR or other
high-precision oracle where practical; ULP/relative/absolute error bounds.

### BM-041: descriptive and bivariate statistics [PLANNED]
Median, quantile/percentile with named interpolation convention, variance/stddev
with explicit ddof, weighted mean/variance, covariance, Pearson correlation,
Spearman (rank/ties), skewness, kurtosis, MAD, IQR, histogram, min/max/count,
mergeable Welford/Pébay state. Separate exact vs approximate quantile APIs.
Acceptance: test finite/missing policy, sorted vs selection algorithms, duplicate
ranks, insufficient samples, cross-validate NumPy/R reference with same convention.

### BM-042: rolling engine [PLANNED]
Generic f32/f64 and integer window adapters, output buffers, streaming state,
centered/trailing/leading windows, min_periods, explicit pad/valid choices,
rolling variance/stddev/covariance/correlation, weighted means, EMA/EWMA,
rolling quantile/median with O(log w) update where suitable, rolling argmin/max,
compensated/periodically rebased sums and variance to control long-run drift.
Acceptance: compare against naive windows for random and adversarial inputs;
complexity measured by varying window size; streaming vs batch equivalence;
clear precision/overflow/missing data behavior and state reset.

### BM-043: normalization/interpolation [PLANNED]
Min-max, z-score, unit norm, robust scale; document constant and zero norm
behavior. Standardization inherently may need a reduction pass plus transform.
Linear/nearest interpolation, explicit extrapolation, sorted-x/duplicates
contracts; optional resampling and nonuniform time axes.
Acceptance: correct multi-pass lower bounds, no extra intermediate allocations,
endpoint cases, shape/domain errors, reference results.

### BM-044: domain-neutral time-series operations [PLANNED]
Diff, lag/lead, percent change, returns/log returns, compound return,
running drawdown, rolling extrema, crossing signals, finite range transforms.
Finance-specific indicators (EMA/MOST, RSI etc.) belong in optional module or
separate crate only if users require them; avoid coupling core to trading.
Acceptance: explicit initial and zero-denominator behavior, no look-ahead,
streaming support for incremental operations; tests against fixtures.

## 5. v0.5: broad types and ecosystem adapters (P1/P2)

### BM-050: capability traits [PLANNED]
Split additive/multiplicative/ordered/signed/float/bitwise capabilities where
needed. Number currently requires Copy + PartialOrd: this excludes non-Copy
BigInt and natural Complex ordering. Add borrowed-value/GAT-backed or separate
expression path for non-Copy types, preserve original fast path. Never clone
heap-backed numbers at every node just for interface uniformity.
Acceptance: common primitive codegen not regressed, generic method availability
reflects mathematical capability, backward migration documented.

### BM-051: additional scalar integrations [PLANNED]
Optional `half` f16/bf16, `rust_decimal` Decimal with checked scale/rounding,
`num-complex` Complex32/64 with magnitude/conjugate and no artificial ordering,
`num-bigint` BigInt/BigUint and optional rational/fixed-point types. Integrate
`num-traits` where it reduces friction without sacrificing explicit policies.
BigInt uses borrowed operands and reuse of owned output storage; decimal accuracy
must not silently become floating point. Narrow types expose storage versus
compute precision. Keep optional dependencies off by default.
Acceptance: type-specific trait tests, allocation measurements and domain
semantics, license review/MSRV matrix; no unsupported operation exposed.

### BM-052: collection ecosystem [PLANNED]
Optional `smallvec`, `arrayvec`, `heapless`, `ndarray` one-dimensional views,
`bytes` typed views only with explicit alignment/endianness, `Arc<[T]>`, Cow,
strided and segmented custom sources, contiguous matrix rows/columns as views.
Prefer safe borrowed slice conversion where available; add adapters rather than
reimplement collections. For maps/sets, require explicit value order semantics.
Acceptance: no flattening for contiguous adapters, stride and negative stride
contracts, no O(n²) indexing, tested optional feature combinations.

### BM-053: interoperability and extension SDK [PLANNED]
Public custom node/operator traits with documented purity, shape and numeric
contract; extension examples; optional serialization for reusable parameters
(not arbitrary closures), typed raw-buffer FFI only on demand with pointer/length
validation and panic containment. no_std+alloc and optional no-alloc core APIs
where justified; feature-unification and target tests.
Acceptance: third-party scalar/source/operation examples compile, audit public
surface, feature graph minimal, semver guarantees before stable.

## 6. v0.6: advanced workloads (P2, demand-driven)

### BM-060: multi-output processing and plan reuse [PLANNED]
Compute related transforms/reductions in one pass where inputs are shared;
prevalidate shapes and caller-provided scratch/output layout. Consider common
subexpression elimination only for pure nodes and when extra registers/loads
are measurably reduced. Avoid global result caching (mutation invalidation and
memory cost); explicit immutable plans if repeated evaluation benefits.

### BM-061: batch/window engines and interoperability [PLANNED]
Chunked data sources, streaming snapshots/mergeable statistics, append-only
incremental computation, large-file adapters with bounded memory; optional
Arrow/Polars interop behind features if users demonstrate demand. GPU compute
is a separate feasibility RFC only for sufficiently large workloads; include
transfer/dispatch overhead and avoid core dependency on GPU runtime.

### BM-062: deployment and packaging [PLANNED]
Cross-platform, WASM and Android tests; Cargo docs examples, API cookbook,
migration guide from Vec/iterators/ndarray; dependency/license/supply-chain checks,
minimum-version CI, reproducible release metadata. Consider C ABI/Python bindings
in separate packages after stable core; do not burden Rust default builds.
Acceptance for 060-062: measured user need, correctness parity, bounded memory,
public examples, documented opt-in costs; otherwise defer rather than overbuild.

## 7. v1.0 release gates (GATE)

1. CI green on supported stable+MSRV, OS/CPU and declared feature matrix. Native
   SIMD exercised on actual hardware, not merely cross-compiled.
2. Documented contracts for every public operation/type, property/differential
   tests, boundary tests, fuzzing and Miri/sanitizer evidence on applicable paths.
3. Unsafe audit for intrinsics and raw adapters; no unchecked user-controlled
   memory access. Panic/error/partial-write guarantees documented.
4. Allocation guarantees verified with tests. Fused contiguous baseline target:
   median within 10% of equivalent optimized hand loop on dedicated representative
   workloads; report exceptions instead of hiding them. This is a target, not a
   current result. No hard timing gate on noisy shared CI runners.
5. Demonstrate that backend choices improve or preserve meaningful performance;
   avoid universal speed claims. Record accuracy differences and opt-in modes.
6. Rustdoc examples tested; clear MSRV, feature matrix, license/copyright/name
   cleared, changelog, migration guide, API/semver review, `cargo package` and
   `cargo publish --dry-run` pass. Publication requires maintainer authorization.
7. No placeholder public feature, TODO panic or disabled test masquerading as
   implemented. Source status updated to VERIFIED only with evidence.

## 8. Execution order and issue dependencies

`BM-008` verification is next. Fix compiler/test issues before increasing scope.
Then `020 -> 021 -> 022` (API completeness), `030 -> 031/032 -> 033 -> 034`
(execution), `035` measurements across all phases, `040 -> 041/042 -> 043/044`
(statistics), `050 -> 051/052 -> 053` (ecosystem), `060-062` only on demand.
Do not delay measurement or numerical contracts until optimization is complete.
Individual issues should include expected semantics, baseline, tests and
acceptance evidence. Keep each change independently reviewable.
