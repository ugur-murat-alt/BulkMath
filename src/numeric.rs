//! Numeric capabilities and explicit integer overflow policies.
//! Floating-point arithmetic always follows IEEE behavior in this release.
use crate::ArithmeticError;
use core::fmt::Debug;

pub type ArithmeticResult<T> = core::result::Result<T, ArithmeticError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    Checked,
    Wrapping,
    Saturating,
}

/// A compile-time policy: no policy vtable or per-element dynamic dispatch.
pub trait Policy {
    const OVERFLOW: Overflow;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Checked;
#[derive(Clone, Copy, Debug, Default)]
pub struct Wrapping;
#[derive(Clone, Copy, Debug, Default)]
pub struct Saturating;
impl Policy for Checked {
    const OVERFLOW: Overflow = Overflow::Checked;
}
impl Policy for Wrapping {
    const OVERFLOW: Overflow = Overflow::Wrapping;
}
impl Policy for Saturating {
    const OVERFLOW: Overflow = Overflow::Saturating;
}

/// Copyable scalar with arithmetic and explicit integer overflow semantics.
/// Implementors may add their own scalar types. Non-Copy types need a different
/// future borrowed-value expression interface; do not force Clone per element.
pub trait Number: Copy + PartialOrd + Debug {
    const ZERO: Self;
    const ONE: Self;
    fn add<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self>;
    fn sub<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self>;
    fn mul<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self>;
    fn div<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self>;
    fn rem<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self>;
    fn abs<P: Policy>(self) -> ArithmeticResult<Self>;
    /// Minimum/maximum propagate NaN for floats, and preserve IEEE signed zero.
    fn minimum(self, rhs: Self) -> Self;
    fn maximum(self, rhs: Self) -> Self;
}

pub trait SignedNumber: Number {
    fn neg<P: Policy>(self) -> ArithmeticResult<Self>;
}

pub trait FloatNumber: SignedNumber {
    fn to_f64(self) -> f64;
    fn is_finite(self) -> bool;
    fn is_nan(self) -> bool;
    #[cfg(feature = "std")]
    fn sqrt(self) -> Self;
    #[cfg(feature = "std")]
    fn ln(self) -> Self;
    #[cfg(feature = "std")]
    fn exp(self) -> Self;
    #[cfg(feature = "std")]
    fn sin(self) -> Self;
    #[cfg(feature = "std")]
    fn cos(self) -> Self;
    #[cfg(feature = "std")]
    fn tan(self) -> Self;
    #[cfg(feature = "std")]
    fn floor(self) -> Self;
    #[cfg(feature = "std")]
    fn ceil(self) -> Self;
    #[cfg(feature = "std")]
    fn round(self) -> Self;
    #[cfg(feature = "std")]
    fn powf(self, exponent: Self) -> Self;
}

macro_rules! integer_common {
    ($t:ty) => {
        const ZERO: Self = 0;
        const ONE: Self = 1;
        #[inline]
        fn add<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self> {
            match P::OVERFLOW {
                Overflow::Checked => self.checked_add(rhs).ok_or(ArithmeticError::Overflow),
                Overflow::Wrapping => Ok(self.wrapping_add(rhs)),
                Overflow::Saturating => Ok(self.saturating_add(rhs)),
            }
        }
        #[inline]
        fn sub<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self> {
            match P::OVERFLOW {
                Overflow::Checked => self.checked_sub(rhs).ok_or(ArithmeticError::Overflow),
                Overflow::Wrapping => Ok(self.wrapping_sub(rhs)),
                Overflow::Saturating => Ok(self.saturating_sub(rhs)),
            }
        }
        #[inline]
        fn mul<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self> {
            match P::OVERFLOW {
                Overflow::Checked => self.checked_mul(rhs).ok_or(ArithmeticError::Overflow),
                Overflow::Wrapping => Ok(self.wrapping_mul(rhs)),
                Overflow::Saturating => Ok(self.saturating_mul(rhs)),
            }
        }
        #[inline]
        fn div<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self> {
            if rhs == 0 {
                return Err(ArithmeticError::DivisionByZero);
            }
            match P::OVERFLOW {
                Overflow::Checked => self.checked_div(rhs).ok_or(ArithmeticError::Overflow),
                Overflow::Wrapping => Ok(self.wrapping_div(rhs)),
                Overflow::Saturating => Ok(self.saturating_div(rhs)),
            }
        }
        #[inline]
        fn rem<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self> {
            if rhs == 0 {
                return Err(ArithmeticError::DivisionByZero);
            }
            match P::OVERFLOW {
                Overflow::Checked => self.checked_rem(rhs).ok_or(ArithmeticError::Overflow),
                // MIN % -1 is mathematically zero; checked mode reports overflow.
                Overflow::Wrapping | Overflow::Saturating => Ok(self.wrapping_rem(rhs)),
            }
        }
        #[inline]
        fn minimum(self, rhs: Self) -> Self {
            core::cmp::min(self, rhs)
        }
        #[inline]
        fn maximum(self, rhs: Self) -> Self {
            core::cmp::max(self, rhs)
        }
    };
}
macro_rules! signed_int {
    ($($t:ty),*) => {$(
        impl Number for $t {
            integer_common!($t);
            #[inline]
            fn abs<P: Policy>(self) -> ArithmeticResult<Self> {
                match P::OVERFLOW {
                    Overflow::Checked => self.checked_abs().ok_or(ArithmeticError::Overflow),
                    Overflow::Wrapping => Ok(self.wrapping_abs()),
                    Overflow::Saturating => Ok(self.saturating_abs()),
                }
            }
        }
        impl SignedNumber for $t {
            #[inline]
            fn neg<P: Policy>(self) -> ArithmeticResult<Self> {
                match P::OVERFLOW {
                    Overflow::Checked => self.checked_neg().ok_or(ArithmeticError::Overflow),
                    Overflow::Wrapping => Ok(self.wrapping_neg()),
                    Overflow::Saturating => Ok(self.saturating_neg()),
                }
            }
        }
    )*};
}
macro_rules! unsigned_int {
    ($($t:ty),*) => {$(
        impl Number for $t {
            integer_common!($t);
            #[inline] fn abs<P: Policy>(self) -> ArithmeticResult<Self> { Ok(self) }
        }
    )*};
}
signed_int!(i8, i16, i32, i64, i128, isize);
unsigned_int!(u8, u16, u32, u64, u128, usize);

macro_rules! float {
    ($($t:ty),*) => {$(
        impl Number for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            #[inline] fn add<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self> { Ok(self + rhs) }
            #[inline] fn sub<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self> { Ok(self - rhs) }
            #[inline] fn mul<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self> { Ok(self * rhs) }
            #[inline] fn div<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self> { Ok(self / rhs) }
            #[inline] fn rem<P: Policy>(self, rhs: Self) -> ArithmeticResult<Self> { Ok(self % rhs) }
            #[inline] fn abs<P: Policy>(self) -> ArithmeticResult<Self> {
                Ok(if self.is_sign_negative() { -self } else { self })
            }
            #[inline] fn minimum(self, rhs: Self) -> Self {
                if self.is_nan() { self } else if rhs.is_nan() { rhs }
                else if self == 0.0 && rhs == 0.0 {
                    if self.is_sign_negative() { self } else { rhs }
                } else if self < rhs { self } else { rhs }
            }
            #[inline] fn maximum(self, rhs: Self) -> Self {
                if self.is_nan() { self } else if rhs.is_nan() { rhs }
                else if self == 0.0 && rhs == 0.0 {
                    if self.is_sign_positive() { self } else { rhs }
                } else if self > rhs { self } else { rhs }
            }
        }
        impl SignedNumber for $t {
            #[inline] fn neg<P: Policy>(self) -> ArithmeticResult<Self> { Ok(-self) }
        }
        impl FloatNumber for $t {
            #[inline] fn to_f64(self) -> f64 { self as f64 }
            #[inline] fn is_finite(self) -> bool { <$t>::is_finite(self) }
            #[inline] fn is_nan(self) -> bool { <$t>::is_nan(self) }
            #[cfg(feature = "std")] #[inline] fn sqrt(self) -> Self { <$t>::sqrt(self) }
            #[cfg(feature = "std")] #[inline] fn ln(self) -> Self { <$t>::ln(self) }
            #[cfg(feature = "std")] #[inline] fn exp(self) -> Self { <$t>::exp(self) }
            #[cfg(feature = "std")] #[inline] fn sin(self) -> Self { <$t>::sin(self) }
            #[cfg(feature = "std")] #[inline] fn cos(self) -> Self { <$t>::cos(self) }
            #[cfg(feature = "std")] #[inline] fn tan(self) -> Self { <$t>::tan(self) }
            #[cfg(feature = "std")] #[inline] fn floor(self) -> Self { <$t>::floor(self) }
            #[cfg(feature = "std")] #[inline] fn ceil(self) -> Self { <$t>::ceil(self) }
            #[cfg(feature = "std")] #[inline] fn round(self) -> Self { <$t>::round(self) }
            #[cfg(feature = "std")] #[inline] fn powf(self, exponent: Self) -> Self { <$t>::powf(self, exponent) }
        }
    )*};
}
float!(f32, f64);
