# Validation report: 0.1.0-alpha.1

This archive contains a source implementation and validation harness, not a
verified build or a production release.

## Environment and evidence

- Generation environment: Linux x86_64.
- `rustc` and `cargo` are absent (checked PATH and searched filesystem).
- Attempt to reach static.rust-lang.org failed DNS resolution, so installation
  of a compiler was unavailable. No Rust build, rustfmt, Clippy, test, Miri,
  sanitizer, SIMD runtime test, example run or benchmark was performed.
- Cargo manifest and CI YAML are checked for parseability as part of archive
  generation; this is not a Rust compiler check. ZIP integrity is checked.
- Rust API documentation reviewed for integer saturating division, AVX
  `_mm256_add_ps` and float classification/sign semantics. This does not
  verify the whole source or declared MSRV.

## Verification status

| Check | Status |
|---|---|
| Source modules and tests written | SOURCE |
| cargo metadata / cargo check / build | NOT RUN |
| cargo test (debug/release/features) | NOT RUN |
| Allocation contract tests | NOT RUN |
| AVX and NEON runtime parity | NOT RUN |
| MSRV 1.75 and no_std + alloc | NOT RUN |
| rustfmt / Clippy / Miri / sanitizer | NOT RUN |
| Benchmark throughput / accuracy | NOT RUN |
| crates.io name availability | NOT CHECKED |
| License and copyright approval | PENDING OWNER |

## Next actions on maintainer machine

```sh
cargo fmt --all
cargo test --all-features
cargo test --no-default-features
cargo test --release --all-features
cargo clippy --all-targets --all-features
cargo run --example quickstart
cargo bench --bench throughput --no-run
cargo bench --bench throughput
```

Also run configured CI on x86 and AArch64, verify 1.75 MSRV, use Miri on the
no-default-features scalar path and native sanitizers/differential tests for
unsafe kernels. Enable formatting gate after the initial formatting pass. Fix
any compilation/logic issues found and record actual results before release.

## Known design limitations

General expression SIMD dispatch and multicore execution are not implemented;
explicit float kernels are separate. VecDeque uses O(1) index access rather than
split-span SIMD. Float reductions and rolling sums are not compensated. Number
requires Copy and partial ordering; non-Copy/unordered types require further
capability design. No stable release or speedup claim is made. The crate name,
initial single-crate layout, Rust 1.75 MSRV and proposed dual license were chosen
for the bootstrap without explicit maintainer confirmation.
