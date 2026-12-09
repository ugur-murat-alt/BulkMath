# Validation report: 0.1.0-alpha.1

This is the 0.1.0-alpha.1 source bootstrap with a validation harness. Compiler,
test and CI results from 9 Dec 2026 are recorded below; checks that did not run
are marked NOT RUN. It is not a production release.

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
- Local run on 9 Dec 2026: Linux x86_64 with AVX2 and no AVX-512; rustc and
  cargo 1.100.1 (stable), rustfmt and Clippy installed. Toolchain 1.75.0 and the
  aarch64 target are not installed locally.
- CI run for commit 72eeced (before the formatting pass), GitHub Actions:
  https://github.com/ugur-murat-alt/BulkMath/actions/runs/48307018275

## Verification status

| Check | Status |
|---|---|
| Source modules and tests written | SOURCE |
| cargo fmt --all -- --check | PASS locally (one formatting pass changed 16 files) |
| cargo test --all-features | PASS locally (22 tests); CI on 72eeced PASS |
| cargo test --no-default-features | PASS locally (21 tests); CI on 72eeced PASS |
| cargo test --no-default-features --features std | PASS locally (22 tests); CI on 72eeced PASS |
| cargo test --release --all-features | PASS locally (22 tests); CI on 72eeced PASS |
| cargo clippy --all-targets --all-features | PASS locally, exit 0, 8 warnings; CI on 72eeced PASS |
| cargo run --example quickstart | PASS locally |
| cargo bench --bench throughput --no-run | PASS locally; CI on 72eeced PASS |
| cargo check --target wasm32-unknown-unknown --no-default-features | PASS locally; CI on 72eeced PASS |
| cargo check --target aarch64-unknown-linux-gnu --all-features | CI on 72eeced PASS; not run locally |
| Allocation contract tests | PASS locally (tests/allocations.rs, debug and release) |
| AVX runtime parity | PASS locally on x86_64 AVX2 (f32 and f64 kernels against scalar, 16 lengths up to 1025, offset starts) |
| NEON runtime parity | PASS in CI on ubuntu-24.04-arm (aarch64); not run locally |
| MSRV 1.75 | CI on 72eeced PASS (ubuntu-latest, 1.75.0 job); not run locally |
| Miri and sanitizers | NOT RUN |
| Benchmark run (throughput, accuracy) | NOT RUN (compile only) |
| crates.io name availability | NOT CHECKED |
| License | MIT OR Apache-2.0 kept by the owner on 9 Dec 2026 |

## Commands and results (9 Dec 2026, local)

```sh
cargo fmt --all                                   # changed 16 files, formatting only
cargo fmt --all -- --check                        # exit 0
cargo test --all-features                         # exit 0, 22 passed
cargo test --no-default-features                  # exit 0, 21 passed
cargo test --no-default-features --features std   # exit 0, 22 passed
cargo test --release --all-features               # exit 0, 22 passed
cargo clippy --all-targets --all-features         # exit 0, 8 warnings, no errors
cargo run --example quickstart                    # exit 0
cargo bench --bench throughput --no-run           # exit 0
cargo check --target wasm32-unknown-unknown --no-default-features   # exit 0
```

The 22 tests of `--all-features` are: lib 0, tests/allocations.rs 1,
tests/expressions.rs 12, tests/kernels.rs 4, tests/statistics.rs 4, doc-tests 1.

Clippy reports seven `should_implement_trait` warnings (methods `add`, `sub`,
`mul`, `div`, `rem`, `neg`, `into_iter`) and one `len_without_is_empty` warning
(trait `Node`, src/expr.rs:10). Renaming them changes the API; that is left to
the maintainer.

## Not run

Miri on the no-default-features scalar path, native sanitizers, the full
`cargo bench --bench throughput` run, MSRV 1.75 on this machine (CI ran it) and
NEON on local hardware (CI ran it on ubuntu-24.04-arm). The formatting gate is
not enabled in `.github/workflows/ci.yml` yet; the initial formatting pass is
done. Fix any compilation or logic issues found and record actual results before
release.

## Known design limitations

General expression SIMD dispatch and multicore execution are not implemented;
explicit float kernels are separate. VecDeque uses O(1) index access rather than
split-span SIMD. Float reductions and rolling sums are not compensated. Number
requires Copy and partial ordering; non-Copy/unordered types require further
capability design. No stable release or speedup claim is made. The crate name,
initial single-crate layout and Rust 1.75 MSRV were chosen for the bootstrap
without explicit maintainer confirmation. The dual license was kept by the owner
on 9 Dec 2026.
