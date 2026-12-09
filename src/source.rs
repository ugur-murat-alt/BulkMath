//! Borrow existing collections without flattening or cloning them.
use crate::expr::{Expr, Input};
use alloc::{boxed::Box, collections::VecDeque, vec::Vec};

/// Random-access data source. `len()` and `at()` must agree for the duration
/// of evaluation. `at(i)` must return element i for i < len(). Implementors
/// should provide O(1) access, not traverse a linked list from its head.
pub trait Source {
    type Item: Copy;
    fn len(&self) -> usize;
    fn at(&self, index: usize) -> Self::Item;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T: Copy> Source for [T] {
    type Item = T;
    #[inline]
    fn len(&self) -> usize {
        <[T]>::len(self)
    }
    #[inline]
    fn at(&self, index: usize) -> T {
        self[index]
    }
}
impl<T: Copy, const N: usize> Source for [T; N] {
    type Item = T;
    #[inline]
    fn len(&self) -> usize {
        N
    }
    #[inline]
    fn at(&self, index: usize) -> T {
        self[index]
    }
}
impl<T: Copy> Source for Vec<T> {
    type Item = T;
    #[inline]
    fn len(&self) -> usize {
        Vec::len(self)
    }
    #[inline]
    fn at(&self, index: usize) -> T {
        self[index]
    }
}
impl<T: Copy> Source for Box<[T]> {
    type Item = T;
    #[inline]
    fn len(&self) -> usize {
        self.as_ref().len()
    }
    #[inline]
    fn at(&self, index: usize) -> T {
        self[index]
    }
}
impl<T: Copy> Source for VecDeque<T> {
    type Item = T;
    #[inline]
    fn len(&self) -> usize {
        VecDeque::len(self)
    }
    #[inline]
    fn at(&self, index: usize) -> T {
        self[index]
    }
}
impl<S: Source + ?Sized> Source for &S {
    type Item = S::Item;
    #[inline]
    fn len(&self) -> usize {
        (**self).len()
    }
    #[inline]
    fn at(&self, index: usize) -> Self::Item {
        (**self).at(index)
    }
}
impl<S: Source + ?Sized> Source for &mut S {
    type Item = S::Item;
    #[inline]
    fn len(&self) -> usize {
        (**self).len()
    }
    #[inline]
    fn at(&self, index: usize) -> Self::Item {
        (**self).at(index)
    }
}

pub trait MathExt: Source {
    #[inline]
    fn math(&self) -> Expr<Input<'_, Self>> {
        Expr::new(Input(self))
    }
}
impl<S: Source + ?Sized> MathExt for S {}
