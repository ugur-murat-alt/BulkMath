//! Single-pass iterator path for linked lists, generators and non-indexed data.
use crate::numeric::ArithmeticResult;
use crate::{ArithmeticError, Checked, Error, Number, Policy, Result};
use alloc::vec::Vec;
use core::{iter::Map, marker::PhantomData};

#[doc(hidden)]
pub type FallibleIter<I, T> = Map<I, fn(T) -> ArithmeticResult<T>>;

pub trait StreamMathExt: Iterator + Sized
where
    Self::Item: Number,
{
    fn math_stream(self) -> Stream<FallibleIter<Self, Self::Item>, Self::Item, Checked> {
        self.math_stream_with::<Checked>()
    }
    fn math_stream_with<P: Policy>(self) -> Stream<FallibleIter<Self, Self::Item>, Self::Item, P> {
        Stream::new(self.map(
            Ok::<Self::Item, ArithmeticError> as fn(Self::Item) -> ArithmeticResult<Self::Item>,
        ))
    }
}
impl<I: Iterator> StreamMathExt for I where I::Item: Number {}

#[must_use = "stream operations are lazy"]
pub struct Stream<I, T, P = Checked> {
    iter: I,
    marker: PhantomData<(T, P)>,
}

macro_rules! stream_scalar {
    ($name:ident, $op:ident) => {
        pub fn $name(self, rhs: T) -> Stream<impl Iterator<Item = ArithmeticResult<T>>, T, P> {
            Stream::new(self.iter.map(move |x| x.and_then(|v| v.$op::<P>(rhs))))
        }
    };
}
impl<I: Iterator<Item = ArithmeticResult<T>>, T: Number, P: Policy> Stream<I, T, P> {
    fn new(iter: I) -> Self {
        Self {
            iter,
            marker: PhantomData,
        }
    }
    stream_scalar!(add_scalar, add);
    stream_scalar!(sub_scalar, sub);
    stream_scalar!(mul_scalar, mul);
    stream_scalar!(div_scalar, div);
    stream_scalar!(rem_scalar, rem);
    pub fn abs(self) -> Stream<impl Iterator<Item = ArithmeticResult<T>>, T, P> {
        Stream::new(self.iter.map(|x| x.and_then(|v| v.abs::<P>())))
    }
    pub fn map<U: Number, F: FnMut(T) -> U>(
        self,
        mut f: F,
    ) -> Stream<impl Iterator<Item = ArithmeticResult<U>>, U, P> {
        Stream::new(self.iter.map(move |x| x.map(&mut f)))
    }
    pub fn collect_vec(self) -> Result<Vec<T>> {
        let mut out = Vec::new();
        for (i, item) in self.iter.enumerate() {
            let value = item.map_err(|e| e.at(i))?;
            if out.len() == out.capacity() {
                out.try_reserve(1).map_err(|_| Error::AllocationFailed)?;
            }
            out.push(value);
        }
        Ok(out)
    }
    pub fn sum(self) -> Result<T> {
        let mut total = T::ZERO;
        for (i, x) in self.iter.enumerate() {
            total = total
                .add::<P>(x.map_err(|e| e.at(i))?)
                .map_err(|e| e.at(i))?;
        }
        Ok(total)
    }
    /// Standard iterator interoperability; error values are not swallowed.
    pub fn into_iter(self) -> impl Iterator<Item = Result<T>> {
        self.iter.enumerate().map(|(i, x)| x.map_err(|e| e.at(i)))
    }
}
