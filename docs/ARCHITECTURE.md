# Architecture

## Current module boundaries

| Module | Responsibility |
|---|---|
| `source` | Borrow existing O(1)-indexed collections |
| `numeric` | Type capabilities and static overflow policy |
| `expr` | Static typed expression nodes, shape validation, evaluation/reductions |
| `stream` | Iterator-backed lazy scalar transformations |
| `mutate` | Immediate in-place operations for contiguous mutable buffers |
| `kernels` | Explicit safe bulk kernel API, scalar/AVX/NEON dispatch |
| `stats` | Finite-only Welford accumulator |
| `rolling` | Incremental windows and monotone deque |
| `error` | Shape, arithmetic, allocation and backend failures |

## Expression execution (implemented source)

```text
borrowed Source / scalar
        |
        v
Input + Binary + Scalar + Unary + Map nodes (typed generics, by value)
        |
        v
shape validation once per evaluation, before output mutation
        |
        v
single logical index loop -> recursively inlined node evaluation
        |
        +--> result Vec
        +--> caller output slice
        +--> reduction / scan
```

Nodes are ordinary generic structs. No boxed expression tree, vtable or temporary
vector is created by the built-in pointwise chain. An optimizer is expected to
inline operations; verify that with release benchmarks and assembly. The number
of data passes is a logical property of this implementation, not a claim about
physical cache traffic. Repeated references can lead to repeated loads, and large
expression trees can increase register pressure and compile time. No algebraic
reassociation or implicit common-subexpression elimination is performed.

The current indexed approach can have bounds checks; LLVM may eliminate them.
`VecDeque` indexing supports wrapping but is not optimized into contiguous spans.
Use iterator path for linked lists to avoid repeated indexing/traversal.

## Kernel execution (implemented source)

```text
slices + output + Backend
        |
        v
check equal lengths -> resolve CPU feature and provisional size threshold
        |
        +--> portable loop (may auto-vectorize)
        +--> x86 AVX (f32/f64)
        +--> aarch64 NEON (f32/f64)
        |
        v
full vectors and portable tail
```

Safe wrappers check equal lengths and runtime CPU support. Borrowing prevents
output alias with input in safe Rust. Intrinsics and raw pointer offsets are
isolated to architecture modules. Unaligned x86 loads/stores and regular ARM
element-aligned loads/stores are used. Loop full-length is rounded down to a
lane multiple; no full vector is loaded beyond the input. Tail uses checked
Rust indexing. Unsafe is not permitted outside explicitly reviewed kernels
without an RFC and safety proof. The tests' counting allocator is test-only.

`Backend::Scalar` means portable Rust loop, NOT a promise of non-vectorized
machine code. `Backend::Auto` currently uses a fixed 128-element cutoff. Forced
unsupported backends error. NEON and AVX are not yet runtime tested here.

## Planned convergence

Static expression nodes will expose lane-capability lowerings for eligible
operations. The planner will select a backend once per expression and evaluate
full lanes plus tail, or use portable fallback. It must preserve per-element
integer overflow error ordering and requested float semantics. Avoid a JIT,
heap AST or dynamic per-element dispatch initially. Unsupported nodes need not
force extra temporary arrays: whole-expression scalar fallback is valid.

Parallel processing is later, opt-in and chunk-based. Do not create threads per
call; do not introduce a global mutable cache. Use calibrated work thresholds.
Reductions have different dependency/accuracy constraints from pointwise math.

## Type and collection extension

`Source::at` returns Copy, so fast primitives do not require cloning. Non-Copy
BigInt and unordered Complex need separate capability paths; extending the
current `Number` directly to those types would be an incorrect design. For
third-party contiguous collections, start with borrowed slices and implement
adapters only if ergonomics/performance warrants them. `Source` users must
keep lengths and indexing stable during evaluation.

## Complexity and allocations

| Operation | Time | Auxiliary memory (excluding caller input/output) |
|---|---|---|
| pointwise chain of k nodes | O(n*k) | O(k) expression metadata, no heap for built-ins |
| eval_into/reduction | O(n*k) | no result allocation |
| eval | O(n*k) | one output vector |
| eval_into_atomic | O(n*k) + copy | O(n) scratch |
| stream | O(n*k) | O(k) adapter state; output may grow |
| rolling sum/mean | O(n) | O(1) |
| rolling extrema | O(n) amortized | O(w) deque |
| Welford summary | O(n) | O(1) |

User callbacks or custom sources may allocate or perform expensive operations;
allocation contracts refer to built-in nodes and ordinary built-in sources.
Sorting/median, normalization, reductions/scans can need different traversal
strategies. Do not promise one pass for operations whose mathematics requires
more work.
