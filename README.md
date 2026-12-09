# BulkMath

**Fused, allocation-aware bulk mathematics for existing Rust collections.**

> Status: `0.1.0-alpha.1`, unverified source bootstrap. No benchmark results or
> successful compiler/test runs are claimed. The repository name and crates.io
> availability have not been cleared. See [VALIDATION.md](VALIDATION.md).

BulkMath is a one-dimensional numeric processing library, not a replacement for
`Vec`, a tensor engine, a dataframe or a general linear algebra library.
The objective is to make a hand-optimized one-pass loop easy to express, without
forcing new containers, intermediate buffers or a runtime expression interpreter.

## Quick start

```toml
[dependencies]
bulkmath = { path = "../bulkmath" }
```

```rust
use bulkmath::prelude::*;

fn main() -> bulkmath::Result<()> {
    let a = vec![1.0_f64, 2.0, 3.0];
    let b = [2.0, 4.0, 6.0];

    // Build a static expression; no arithmetic or intermediate buffers yet.
    let expr = a.math().add(&b).mul_scalar(2.0).sub_scalar(1.0);

    assert_eq!(expr.eval()?, [5.0, 11.0, 17.0]);
    assert_eq!(expr.sum()?, 33.0);

    let mut output = [0.0; 3];
    expr.eval_into(&mut output)?; // no output allocation
    assert_eq!(output, [5.0, 11.0, 17.0]);
    Ok(())
}
```

```rust
use bulkmath::{prelude::*, kernels::{self, Backend}};
let mut integers = [250_u8, 255];
integers.math_mut().add_scalar_with::<Saturating>(10).unwrap();
assert_eq!(integers, [255, 255]);

let values = [1.0_f32, 2.0, 3.0];
let mut out = [0.0; 3];
kernels::affine_f32_into(&values, 2.0, 1.0, &mut out, Backend::Auto).unwrap();
assert_eq!(out, [3.0, 5.0, 7.0]);
```

The explicit `kernels` API selects portable loops, AVX or AArch64 NEON; the
arbitrary expression API is a separate generic path and relies on the compiler's
optimizer for now. Automatic SIMD fusion for arbitrary expressions is a roadmap
item, not a feature of this alpha.

## Implementation inventory

| Capability | Source status |
|---|---|
| `Vec`, slice, fixed array, boxed slice | Borrowed, indexed expressions |
| `VecDeque` | Indexed expressions; split-span SIMD is planned |
| `LinkedList`, generators, other iterators | `iter().copied().math_stream()` / `into_iter().math_stream()` |
| Custom collections | Implement `Source` for O(1) indexing, or use iterators |
| i8..i128, isize, u8..u128, usize, f32, f64 | Numeric policies and pointwise operations |
| f16, bf16, Decimal, Complex, BigInt | Roadmap; no support claimed |
| Arithmetic / comparisons / absolute value / signed negation | Static fused expression nodes |
| sqrt, ln, exp, sin, cos, tan, floor, ceil, round, powf | `std` feature, scalar expression path |
| Sum, product, min/max, cumulative sum, boolean count, custom fold | Fused, no intermediate vector |
| Mean, Welford summary | Finite f32/f64, f64 accumulator |
| Rolling sum, mean, min, max | Finite f64; complete windows, O(n) |
| Output reuse / immediate in-place / atomic scratch output | Explicit APIs |
| SIMD add/sub/mul/div/affine for f32/f64 | AVX and AArch64 NEON; portable fallback |
| Automatic expression SIMD / parallel / mixed-type arithmetic | Roadmap |
| `no_std` + `alloc` | Source configured; compilation unverified |

## APIs and semantics

- `eval()` allocates the result, not intermediate collections; expression
  construction itself borrows inputs and holds static nodes by value.
- `eval_into()` requires an exactly sized output. Shape errors write nothing.
  Arithmetic errors leave the successful prefix written. `eval_into_atomic()`
  uses a scratch buffer and preserves output on returned errors.
- `sum()`, `product()`, `min_max()` and `fold()` consume values directly.
  `a.math().mul(&b).sum()` is a one-pass dot product with same-type accumulation.
- `math_mut()` is immediate and scalar-operation based, not a lazy transaction.
- Integer overflow defaults to `Checked`; use `eval_with::<Wrapping>()`,
  `eval_with::<Saturating>()` or corresponding output/reduction methods.
- Float arithmetic is IEEE (NaN/Inf propagate according to operation); integer
  policies do not turn floats into checked finite arithmetic. Statistics and
  rolling functions explicitly reject non-finite values.
- Empty sum is zero; empty product is one; empty min/max, mean, stats are errors.
- Operands must have identical length; there is no silent truncation or implicit
  broadcasting beyond scalar operands, nor implicit numeric casts.
- See [NUMERICS.md](docs/NUMERICS.md) for edge cases and precision limitations.

## Development

Proposed MSRV: Rust 1.75.0, edition 2021. The declared MSRV is a target until CI
passes. No external Cargo dependencies are used in the bootstrap.

```sh
rustup toolchain install stable --component rustfmt --component clippy
cargo +stable fmt --all
cargo +stable test --all-features
cargo +stable test --no-default-features
cargo +stable test --release --all-features
cargo +stable clippy --all-targets --all-features
cargo +stable run --example quickstart
cargo +stable bench --bench throughput
```

Features:

| Feature | Effect |
|---|---|
| `std` | Standard-library error integration and transcendental math |
| `simd` (default; implies `std`) | Runtime feature detection, AVX/NEON kernels |
| `--no-default-features` | `no_std` + `alloc`, portable kernels and basic math |

No allocator-free claim is made for the entire library. Buffer/reduction APIs
can avoid heap allocations, whereas returning `Vec` needs `alloc`.

## Repository guide

- [ROADMAP.md](ROADMAP.md): detailed staged delivery plan and release gates.
- [AGENTS.md](AGENTS.md): engineering rules for human and automated contributors.
- [ARCHITECTURE.md](docs/ARCHITECTURE.md): source, expression, kernel, dispatch design.
- [NUMERICS.md](docs/NUMERICS.md): numeric behavior and failure semantics.
- [PERFORMANCE.md](docs/PERFORMANCE.md): reproducible measurement protocol.
- [VALIDATION.md](VALIDATION.md): verification evidence and limitations.
- [CONTRIBUTING.md](CONTRIBUTING.md): workflow for contributions.

## License

Proposed dual license MIT OR Apache-2.0, at your option. Review licensing and
copyright ownership before first public release. No upstream project source was
copied into the implementation; the architecture-specific kernels use standard
Rust intrinsics. External documentation links are references, not dependencies.
