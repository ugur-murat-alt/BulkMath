# Agent and contributor instructions

## Mission
BulkMath is a low-allocation, high-throughput one-dimensional math library over
existing Rust collections. Preserve correct numerical semantics and existing
public APIs; do not optimize by changing the mathematical contract. Read README,
ROADMAP, docs/ARCHITECTURE, docs/NUMERICS and VALIDATION before modifying code.

## First task
The source bootstrap is unverified. Run rustfmt, cargo test in default/no-default
and release modes, clippy, example and benchmark compile on a Rust-enabled
machine. Resolve real compiler/test failures first. Record commands/results in
VALIDATION.md; never mark a check green if it did not run. Run x86 AVX and ARM
NEON differential tests on matching hardware. If environment prevents execution,
state that explicitly, do not invent results. Do not publish without authorization.

## Workflow
1. Read the relevant roadmap issue and document operation-specific semantics.
2. Implement safe reference path and tests first; verify existing behavior.
3. Add optimization in small reviewable changes, test against reference.
4. Measure equal semantics, allocation and input sizes with raw reproducible data.
5. Update docs, coverage matrix, roadmap status and changelog. Keep tests enabled.

## Required engineering rules
- Stable Rust/MSRV target; no nightly or platform-only dependency in defaults.
- Keep one crate and zero external dependencies until a measured, documented need.
- Use static generic dispatch in inner loops; runtime dispatch at workload boundary.
- No eager temporary collections for ordinary pointwise chains or reductions.
- Do not add implicit type conversions, silent length truncation, hidden copies or
  globally enabled fast-math. Treat integer overflow, float precision, NaN, signed
  zero, rounding, empty inputs and output mutation as public API semantics.
- Prefer safe loops/iterators. `unsafe` limited to reviewed kernels, with SAFETY
  comments proving feature support, bounds, alignment, aliasing and initialization.
  Do not use unchecked indexing merely to claim speed. Miri for scalar path and
  native differential/sanitizer tests for architecture-specific code.
- Do not fake support for extended numeric types; Complex is unordered, BigInt
  is not Copy. Use capabilities and borrowed paths instead of coercion.
- Use monotone queues/incremental algorithms for windows where correct; document
  numerical error accumulation and operations that inherently need multiple passes.
- Do not add unbounded pools, global result caching, background threads or GPU
  dependencies without benchmark and architectural evidence.
- Include baseline direct Rust loops and fused iterators, not only intentionally
  inefficient eager comparisons. No fabricated benchmarks or claim of best speed.
- Changes to Cargo dependencies, features, MSRV, license and public APIs require
  documented rationale and maintainer review. Use proposed license until owner confirms.

## Completion definition
A task is complete only when code, documentation, boundary/error cases, actual
verification and applicable performance evidence are present. If a requirement
is not implemented or cannot be verified, leave it planned/unverified explicitly.
