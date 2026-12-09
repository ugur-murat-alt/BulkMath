# Contributing

Start with the current roadmap and `AGENTS.md`. Open an issue or RFC for changes
that alter public numerical behavior, dependencies or execution planning.

1. Check existing tests and define expected numeric/shape behavior.
2. Add a reference test covering normal, boundary, empty and error cases.
3. Implement the smallest correct change; benchmark performance-critical work.
4. Run `cargo fmt --all`, `cargo test --all-features`,
   `cargo test --no-default-features`, `cargo test --release --all-features`,
   `cargo clippy --all-targets --all-features` and relevant target checks.
5. Update docs and changelog, include actual evidence. For SIMD, test on actual
   target hardware, prove raw memory invariants and include tail/unaligned tests.

PR checklist: numerical contracts preserved; allocation behavior tested;
no silent truncation/casts; feature and target combinations tested; no unnecessary
unsafe/dependencies; benchmark data attached for speed claims; limitations clear.

Licensing proposal: contributions under MIT OR Apache-2.0, pending maintainer
confirmation before public release. Do not copy code from other libraries without
license/attribution review.
