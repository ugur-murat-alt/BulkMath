//! Static expression trees. Shape checks happen once, before traversal.
use crate::error::{check_len, reserve_vec};
use crate::numeric::{ArithmeticResult, SignedNumber};
use crate::{Checked, Error, FloatNumber, Number, Policy, Result, Source};
use alloc::vec::Vec;
use core::marker::PhantomData;

/// Public for custom expression nodes. `at` is called only after successful
/// shape validation and with an in-bounds index. Nodes should be pure.
pub trait Node {
    type Item: Copy;
    fn len(&self) -> Result<usize>;
    fn at<P: Policy>(&self, index: usize) -> ArithmeticResult<Self::Item>;
}

#[doc(hidden)]
pub struct Input<'a, S: ?Sized>(pub(crate) &'a S);
impl<S: Source + ?Sized> Node for Input<'_, S> {
    type Item = S::Item;
    #[inline]
    fn len(&self) -> Result<usize> {
        Ok(self.0.len())
    }
    #[inline]
    fn at<P: Policy>(&self, index: usize) -> ArithmeticResult<Self::Item> {
        Ok(self.0.at(index))
    }
}

#[must_use = "expressions are lazy; call an evaluation or reduction method"]
pub struct Expr<N>(N);

impl<N: Node> Expr<N> {
    pub fn new(node: N) -> Self {
        Self(node)
    }
    pub fn len(&self) -> Result<usize> {
        self.0.len()
    }
    pub fn is_empty(&self) -> Result<bool> {
        Ok(self.len()? == 0)
    }

    /// One output allocation; no intermediate collection.
    pub fn eval(&self) -> Result<Vec<N::Item>> {
        self.eval_with::<Checked>()
    }
    pub fn eval_with<P: Policy>(&self) -> Result<Vec<N::Item>> {
        let len = self.len()?;
        let mut out = reserve_vec(len)?;
        for i in 0..len {
            out.push(self.0.at::<P>(i).map_err(|e| e.at(i))?);
        }
        Ok(out)
    }

    /// Allocation-free. Shape errors leave `out` untouched. Arithmetic errors
    /// leave the successfully evaluated prefix written; the rest is untouched.
    pub fn eval_into(&self, out: &mut [N::Item]) -> Result<()> {
        self.eval_into_with::<Checked>(out)
    }
    pub fn eval_into_with<P: Policy>(&self, out: &mut [N::Item]) -> Result<()> {
        check_len(self.len()?, out.len())?;
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.0.at::<P>(i).map_err(|e| e.at(i))?;
        }
        Ok(())
    }
    /// Transactional with respect to reported shape/arithmetic/allocation errors.
    /// Uses one scratch allocation. Not a rollback guarantee for user panics.
    pub fn eval_into_atomic(&self, out: &mut [N::Item]) -> Result<()> {
        self.eval_into_atomic_with::<Checked>(out)
    }
    pub fn eval_into_atomic_with<P: Policy>(&self, out: &mut [N::Item]) -> Result<()> {
        check_len(self.len()?, out.len())?;
        let tmp = self.eval_with::<P>()?;
        out.copy_from_slice(&tmp);
        Ok(())
    }

    /// Lazy custom transformation. Callbacks should be pure and may panic.
    pub fn map<F, U>(self, f: F) -> Expr<MapNode<N, F, U>>
    where
        F: Fn(N::Item) -> U,
        U: Copy,
    {
        Expr(MapNode {
            input: self.0,
            f,
            marker: PhantomData,
        })
    }

    /// Fold a fused expression without allocating a result collection.
    pub fn fold<A, F>(&self, initial: A, f: F) -> Result<A>
    where
        F: FnMut(A, N::Item) -> A,
    {
        self.fold_with::<Checked, A, F>(initial, f)
    }
    pub fn fold_with<P: Policy, A, F>(&self, mut initial: A, mut f: F) -> Result<A>
    where
        F: FnMut(A, N::Item) -> A,
    {
        for i in 0..self.len()? {
            initial = f(initial, self.0.at::<P>(i).map_err(|e| e.at(i))?);
        }
        Ok(initial)
    }
}

#[doc(hidden)]
pub struct MapNode<N, F, U> {
    input: N,
    f: F,
    marker: PhantomData<U>,
}
impl<N: Node, F: Fn(N::Item) -> U, U: Copy> Node for MapNode<N, F, U> {
    type Item = U;
    #[inline]
    fn len(&self) -> Result<usize> {
        self.input.len()
    }
    #[inline]
    fn at<P: Policy>(&self, index: usize) -> ArithmeticResult<U> {
        Ok((self.f)(self.input.at::<P>(index)?))
    }
}

#[doc(hidden)]
pub trait BinaryOp<T: Copy> {
    type Output: Copy;
    fn apply<P: Policy>(a: T, b: T) -> ArithmeticResult<Self::Output>;
}
#[doc(hidden)]
pub trait UnaryOp<T: Copy> {
    type Output: Copy;
    fn apply<P: Policy>(a: T) -> ArithmeticResult<Self::Output>;
}
#[doc(hidden)]
pub struct Binary<L, R, O> {
    left: L,
    right: R,
    marker: PhantomData<O>,
}
impl<L: Node, R: Node<Item = L::Item>, O: BinaryOp<L::Item>> Node for Binary<L, R, O> {
    type Item = O::Output;
    #[inline]
    fn len(&self) -> Result<usize> {
        let n = self.left.len()?;
        check_len(n, self.right.len()?)?;
        Ok(n)
    }
    #[inline]
    fn at<P: Policy>(&self, index: usize) -> ArithmeticResult<Self::Item> {
        O::apply::<P>(self.left.at::<P>(index)?, self.right.at::<P>(index)?)
    }
}
#[doc(hidden)]
pub struct Scalar<N: Node, O> {
    input: N,
    value: N::Item,
    marker: PhantomData<O>,
}
impl<N: Node, O: BinaryOp<N::Item>> Node for Scalar<N, O> {
    type Item = O::Output;
    #[inline]
    fn len(&self) -> Result<usize> {
        self.input.len()
    }
    #[inline]
    fn at<P: Policy>(&self, index: usize) -> ArithmeticResult<Self::Item> {
        O::apply::<P>(self.input.at::<P>(index)?, self.value)
    }
}
#[doc(hidden)]
pub struct Unary<N, O> {
    input: N,
    marker: PhantomData<O>,
}
impl<N: Node, O: UnaryOp<N::Item>> Node for Unary<N, O> {
    type Item = O::Output;
    #[inline]
    fn len(&self) -> Result<usize> {
        self.input.len()
    }
    #[inline]
    fn at<P: Policy>(&self, index: usize) -> ArithmeticResult<Self::Item> {
        O::apply::<P>(self.input.at::<P>(index)?)
    }
}

macro_rules! arithmetic_op {
    ($name:ident, $method:ident) => {
        #[doc(hidden)]
        pub struct $name;
        impl<T: Number> BinaryOp<T> for $name {
            type Output = T;
            #[inline]
            fn apply<P: Policy>(a: T, b: T) -> ArithmeticResult<T> {
                a.$method::<P>(b)
            }
        }
    };
}
arithmetic_op!(Add, add);
arithmetic_op!(Sub, sub);
arithmetic_op!(Mul, mul);
arithmetic_op!(Div, div);
arithmetic_op!(Rem, rem);
macro_rules! minmax_op {
    ($name:ident, $method:ident) => {
        #[doc(hidden)]
        pub struct $name;
        impl<T: Number> BinaryOp<T> for $name {
            type Output = T;
            #[inline]
            fn apply<P: Policy>(a: T, b: T) -> ArithmeticResult<T> {
                Ok(a.$method(b))
            }
        }
    };
}
minmax_op!(Min, minimum);
minmax_op!(Max, maximum);
macro_rules! compare_op {
    ($name:ident, $operator:tt) => {
        #[doc(hidden)] pub struct $name;
        impl<T: Number> BinaryOp<T> for $name {
            type Output = bool;
            #[inline] fn apply<P: Policy>(a: T, b: T) -> ArithmeticResult<bool> {
                Ok(a $operator b)
            }
        }
    };
}
compare_op!(Eq, ==);
compare_op!(Ne, !=);
compare_op!(Gt, >);
compare_op!(Ge, >=);
compare_op!(Lt, <);
compare_op!(Le, <=);

macro_rules! binary_methods {
    ($method:ident, $expr:ident, $scalar:ident, $op:ident) => {
        #[inline]
        pub fn $method<'a, S: Source<Item = N::Item> + ?Sized>(
            self,
            rhs: &'a S,
        ) -> Expr<Binary<N, Input<'a, S>, $op>> {
            self.$expr(Expr::new(Input(rhs)))
        }
        #[inline]
        pub fn $expr<R: Node<Item = N::Item>>(self, rhs: Expr<R>) -> Expr<Binary<N, R, $op>> {
            Expr(Binary {
                left: self.0,
                right: rhs.0,
                marker: PhantomData,
            })
        }
        #[inline]
        pub fn $scalar(self, rhs: N::Item) -> Expr<Scalar<N, $op>> {
            Expr(Scalar {
                input: self.0,
                value: rhs,
                marker: PhantomData,
            })
        }
    };
}
impl<N: Node> Expr<N>
where
    N::Item: Number,
{
    binary_methods!(add, add_expr, add_scalar, Add);
    binary_methods!(sub, sub_expr, sub_scalar, Sub);
    binary_methods!(mul, mul_expr, mul_scalar, Mul);
    binary_methods!(div, div_expr, div_scalar, Div);
    binary_methods!(rem, rem_expr, rem_scalar, Rem);
    binary_methods!(minimum, minimum_expr, minimum_scalar, Min);
    binary_methods!(maximum, maximum_expr, maximum_scalar, Max);
    binary_methods!(eq, eq_expr, eq_scalar, Eq);
    binary_methods!(ne, ne_expr, ne_scalar, Ne);
    binary_methods!(gt, gt_expr, gt_scalar, Gt);
    binary_methods!(ge, ge_expr, ge_scalar, Ge);
    binary_methods!(lt, lt_expr, lt_scalar, Lt);
    binary_methods!(le, le_expr, le_scalar, Le);
    pub fn abs(self) -> Expr<Unary<N, Abs>> {
        Expr(Unary {
            input: self.0,
            marker: PhantomData,
        })
    }
    pub fn sum(&self) -> Result<N::Item> {
        self.sum_with::<Checked>()
    }
    pub fn sum_with<P: Policy>(&self) -> Result<N::Item> {
        let mut value = N::Item::ZERO;
        for i in 0..self.len()? {
            value = value
                .add::<P>(self.0.at::<P>(i).map_err(|e| e.at(i))?)
                .map_err(|e| e.at(i))?;
        }
        Ok(value)
    }
    pub fn product(&self) -> Result<N::Item> {
        self.product_with::<Checked>()
    }
    pub fn product_with<P: Policy>(&self) -> Result<N::Item> {
        let mut value = N::Item::ONE;
        for i in 0..self.len()? {
            value = value
                .mul::<P>(self.0.at::<P>(i).map_err(|e| e.at(i))?)
                .map_err(|e| e.at(i))?;
        }
        Ok(value)
    }
    /// Empty input is an error. NaN propagates. Uses a single pass.
    pub fn min_max(&self) -> Result<(N::Item, N::Item)> {
        self.min_max_with::<Checked>()
    }
    pub fn min_max_with<P: Policy>(&self) -> Result<(N::Item, N::Item)> {
        let len = self.len()?;
        if len == 0 {
            return Err(Error::EmptyInput);
        }
        let first = self.0.at::<P>(0).map_err(|e| e.at(0))?;
        let (mut low, mut high) = (first, first);
        for i in 1..len {
            let x = self.0.at::<P>(i).map_err(|e| e.at(i))?;
            low = low.minimum(x);
            high = high.maximum(x);
        }
        Ok((low, high))
    }
    pub fn cumsum(&self) -> Result<Vec<N::Item>> {
        self.cumsum_with::<Checked>()
    }
    pub fn cumsum_with<P: Policy>(&self) -> Result<Vec<N::Item>> {
        let len = self.len()?;
        let mut out = reserve_vec(len)?;
        let mut acc = N::Item::ZERO;
        for i in 0..len {
            acc = acc
                .add::<P>(self.0.at::<P>(i).map_err(|e| e.at(i))?)
                .map_err(|e| e.at(i))?;
            out.push(acc);
        }
        Ok(out)
    }
}
#[doc(hidden)]
pub struct Abs;
impl<T: Number> UnaryOp<T> for Abs {
    type Output = T;
    #[inline]
    fn apply<P: Policy>(a: T) -> ArithmeticResult<T> {
        a.abs::<P>()
    }
}
#[doc(hidden)]
pub struct Neg;
impl<T: SignedNumber> UnaryOp<T> for Neg {
    type Output = T;
    #[inline]
    fn apply<P: Policy>(a: T) -> ArithmeticResult<T> {
        a.neg::<P>()
    }
}
impl<N: Node> Expr<N>
where
    N::Item: SignedNumber,
{
    pub fn neg(self) -> Expr<Unary<N, Neg>> {
        Expr(Unary {
            input: self.0,
            marker: PhantomData,
        })
    }
}
impl<N: Node<Item = bool>> Expr<N> {
    pub fn count_true(&self) -> Result<usize> {
        self.fold(0, |n, x| n + if x { 1 } else { 0 })
    }
}
impl<N: Node> Expr<N>
where
    N::Item: FloatNumber,
{
    /// Fused finite-only Welford statistics with f64 accumulation.
    pub fn stats(&self) -> Result<crate::stats::Summary> {
        let mut state = crate::stats::Accumulator::new();
        for i in 0..self.len()? {
            state
                .push(self.0.at::<Checked>(i).map_err(|e| e.at(i))?.to_f64())
                .map_err(|e| e.at(i))?;
        }
        state.finish()
    }
    pub fn mean(&self) -> Result<f64> {
        let len = self.len()?;
        if len == 0 {
            return Err(Error::EmptyInput);
        }
        let mut mean = 0.0_f64;
        for i in 0..len {
            let x = self.0.at::<Checked>(i).map_err(|e| e.at(i))?.to_f64();
            if !x.is_finite() {
                return Err(crate::ArithmeticError::NonFinite.at(i));
            }
            mean += (x - mean) / (i + 1) as f64;
            if !mean.is_finite() {
                return Err(crate::ArithmeticError::Overflow.at(i));
            }
        }
        Ok(mean)
    }
}
#[cfg(feature = "std")]
macro_rules! float_unary {
    ($name:ident, $method:ident) => {
        #[doc(hidden)]
        pub struct $name;
        impl<T: FloatNumber> UnaryOp<T> for $name {
            type Output = T;
            #[inline]
            fn apply<P: Policy>(a: T) -> ArithmeticResult<T> {
                Ok(a.$method())
            }
        }
        impl<N: Node> Expr<N>
        where
            N::Item: FloatNumber,
        {
            #[inline]
            pub fn $method(self) -> Expr<Unary<N, $name>> {
                Expr(Unary {
                    input: self.0,
                    marker: PhantomData,
                })
            }
        }
    };
}
#[cfg(feature = "std")]
float_unary!(Sqrt, sqrt);
#[cfg(feature = "std")]
float_unary!(Ln, ln);
#[cfg(feature = "std")]
float_unary!(Exp, exp);
#[cfg(feature = "std")]
float_unary!(Sin, sin);
#[cfg(feature = "std")]
float_unary!(Cos, cos);
#[cfg(feature = "std")]
float_unary!(Tan, tan);
#[cfg(feature = "std")]
float_unary!(Floor, floor);
#[cfg(feature = "std")]
float_unary!(Ceil, ceil);
#[cfg(feature = "std")]
float_unary!(Round, round);
#[cfg(feature = "std")]
#[doc(hidden)]
pub struct Powf;
#[cfg(feature = "std")]
impl<T: FloatNumber> BinaryOp<T> for Powf {
    type Output = T;
    #[inline]
    fn apply<P: Policy>(a: T, b: T) -> ArithmeticResult<T> {
        Ok(a.powf(b))
    }
}
#[cfg(feature = "std")]
impl<N: Node> Expr<N>
where
    N::Item: FloatNumber,
{
    binary_methods!(powf, powf_expr, powf_scalar, Powf);
}
