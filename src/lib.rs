//! Fused bulk mathematics over existing Rust collections.
//!
//! Pointwise expressions are lazy, statically dispatched and evaluated in a
//! single logical traversal. The explicit `kernels` API offers runtime-dispatched
//! SIMD for selected floating-point operations. General expressions rely on
//! compiler optimization; they do not yet use the explicit SIMD backend.
//!
//! ```
//! use bulkmath::prelude::*;
//! let a = vec![1_i32, 2, 3];
//! let b = [4, 5, 6];
//! let result = a.math().add(&b).mul_scalar(2).eval().unwrap();
//! assert_eq!(result, [10, 14, 18]);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![deny(unsafe_op_in_unsafe_fn)]
extern crate alloc;

pub mod error;
pub mod expr;
pub mod kernels;
pub mod mutate;
pub mod numeric;
pub mod rolling;
pub mod source;
pub mod stats;
pub mod stream;

pub use error::{ArithmeticError, Error, Result};
pub use expr::Expr;
pub use mutate::MathMutExt;
pub use numeric::{Checked, FloatNumber, Number, Policy, Saturating, Wrapping};
pub use source::{MathExt, Source};
pub use stream::StreamMathExt;

/// Common extension traits and policies.
pub mod prelude {
    pub use crate::{Checked, MathExt, MathMutExt, Saturating, StreamMathExt, Wrapping};
}
