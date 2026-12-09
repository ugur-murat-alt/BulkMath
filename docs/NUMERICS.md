# Numerical and error contract (alpha)

## Integer arithmetic

| Event | Checked (default) | Wrapping | Saturating |
|---|---|---|---|
| +, -, * overflow | indexed Overflow | modulo bit width | clamp to range |
| signed MIN / -1 | indexed Overflow | MIN | MAX |
| signed MIN % -1 | indexed Overflow | 0 | 0 |
| divide/remainder by zero | indexed DivisionByZero | same | same |
| signed MIN neg/abs | indexed Overflow | MIN | MAX |

Integer division/remainder follows Rust truncation-toward-zero semantics.
Unsigned negation is not exposed. Unsigned abs is identity. Same-type sum and
product have the same policy at each step, left-to-right, so checked reductions
may error on intermediate overflow even when a later value could cancel it.
Widened accumulation is explicitly planned, not implicit. Debug/release semantics
must agree. No implicit cast or cross-type arithmetic in the current API.

## Floating point

f32/f64 use Rust IEEE operations. `Checked`, `Wrapping`, `Saturating` do not
alter float arithmetic. Divide by zero can produce Inf/NaN; no integer-like
error. Comparisons use Rust partial ordering (`NaN != NaN`, ordered comparisons
with NaN false). `minimum`/`maximum` propagate NaN and choose -0 for min / +0 for
max when signs differ. NaN payload/sign stability is not guaranteed. Remainder
uses `%`, not Euclidean remainder. Floating reductions currently use the same
type and left-to-right addition/multiplication. No guaranteed compensated sum,
bitwise cross-platform reproducibility or fast approximate transcendentals.
Explicit affine kernels compute multiply then add, not an explicitly fused FMA.
Do not enable compiler fast-math flags in correctness baselines.

Transcendentals require `std`; domain failures follow Rust float behavior. Some
platform libm functions have implementation-dependent precision. A future `Fast`
mode must name numerical relaxations and document measured error.

## Statistics and windows

- `stats()` is finite-only, f64 accumulation for f32/f64, Welford population
  variance M2/n and sample variance M2/(n-1). Sample variance None when n=1.
  Min/max preserve signed-zero policy. A negative M2 due to roundoff is clamped
  to zero. Empty returns EmptyInput. No promise of exactness for count > 2^53.
- `mean()` uses incremental mean without computing variance, finite-only.
- Reject nonfinite inputs at original zero-based index; intermediate arithmetic
  overflow in these routines returns Overflow. Extreme finite inputs can be
  rejected even if a more robust algorithm could produce a finite answer.
- Rolling sum/mean: incremental f64 addition/subtraction with finite checks,
  susceptible to cancellation and accumulated rounding drift. Compensated and
  rebased versions are roadmap work. Do not use as an exact accounting engine.
- Rolling min/max: finite values, total ordering for signed zero; equal values
  remove the older deque index (value result unaffected). O(n) amortized.
- Window length must satisfy 1 <= window <= input length. Output length is
  n-w+1. No NaN skipping, warm-up values, alignment padding, or implicit partial
  windows. Output index 0 corresponds to input window [0, w).

## Shape / allocation / output

All binary indexed operands and output slices must be exactly equal length.
Check expression subtree shape before evaluation. Errors identify first failing
logical element under serial evaluation. Shape errors never modify output.
`eval_into` and `math_mut` leave the successful prefix changed. `eval_into_atomic`
uses scratch and preserves caller buffer on returned errors. `eval` drops a
partial private vector on failure. `try_reserve` failures are mapped to
AllocationFailed where used, but arbitrary user callbacks, allocator aborts or
panics cannot be promised recoverable. User callbacks should be pure for lazy
expressions; custom panics propagate. `eval_into_atomic` does not promise
rollback of external callback side effects.
