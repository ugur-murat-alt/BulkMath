//! In-place scalar operations for contiguous storage.
use crate::{Checked, Number, Policy, Result};

pub trait MathMutExt<T: Number> {
    fn math_mut(&mut self) -> MathMut<'_, T>;
}
impl<T: Number, C: AsMut<[T]> + ?Sized> MathMutExt<T> for C {
    fn math_mut(&mut self) -> MathMut<'_, T> {
        MathMut {
            values: self.as_mut(),
        }
    }
}
pub struct MathMut<'a, T> {
    values: &'a mut [T],
}
macro_rules! mutate {
    ($name:ident, $with:ident, $op:ident) => {
        /// Changes the successful prefix only if an arithmetic error occurs.
        pub fn $name(&mut self, rhs: T) -> Result<()> {
            self.$with::<Checked>(rhs)
        }
        pub fn $with<P: Policy>(&mut self, rhs: T) -> Result<()> {
            for (i, value) in self.values.iter_mut().enumerate() {
                *value = (*value).$op::<P>(rhs).map_err(|e| e.at(i))?;
            }
            Ok(())
        }
    };
}
impl<T: Number> MathMut<'_, T> {
    mutate!(add_scalar, add_scalar_with, add);
    mutate!(sub_scalar, sub_scalar_with, sub);
    mutate!(mul_scalar, mul_scalar_with, mul);
    mutate!(div_scalar, div_scalar_with, div);
    mutate!(rem_scalar, rem_scalar_with, rem);
    /// One pass, no allocation. Unlike `Expr`, this mutates immediately.
    pub fn map(&mut self, f: impl FnMut(T) -> T) {
        let mut f = f;
        for value in self.values.iter_mut() {
            *value = f(*value);
        }
    }
}
