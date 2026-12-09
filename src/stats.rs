//! Finite-only, one-pass Welford statistics. No heap allocation.
use crate::numeric::{ArithmeticResult, Number};
use crate::{ArithmeticError, Error, Result};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean: f64,
    pub min: f64,
    pub max: f64,
    pub population_variance: f64,
    /// None for fewer than two observations.
    pub sample_variance: Option<f64>,
}
impl Summary {
    #[cfg(feature = "std")]
    pub fn population_stddev(&self) -> f64 {
        self.population_variance.sqrt()
    }
    #[cfg(feature = "std")]
    pub fn sample_stddev(&self) -> Option<f64> {
        self.sample_variance.map(f64::sqrt)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Accumulator {
    count: usize,
    mean: f64,
    m2: f64,
    min: f64,
    max: f64,
}
impl Default for Accumulator {
    fn default() -> Self {
        Self::new()
    }
}
impl Accumulator {
    pub const fn new() -> Self {
        Self {
            count: 0,
            mean: 0.0,
            m2: 0.0,
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
        }
    }
    /// Rejects non-finite input/intermediates, preserving the previous state.
    pub fn push(&mut self, x: f64) -> ArithmeticResult<()> {
        if !x.is_finite() {
            return Err(ArithmeticError::NonFinite);
        }
        let n = self.count.checked_add(1).ok_or(ArithmeticError::Overflow)?;
        let delta = x - self.mean;
        let mean = self.mean + delta / n as f64;
        let m2 = self.m2 + delta * (x - mean);
        if !mean.is_finite() || !m2.is_finite() {
            return Err(ArithmeticError::Overflow);
        }
        self.count = n;
        self.mean = mean;
        self.m2 = m2;
        self.min = Number::minimum(self.min, x);
        self.max = Number::maximum(self.max, x);
        Ok(())
    }
    pub fn finish(self) -> Result<Summary> {
        if self.count == 0 {
            return Err(Error::EmptyInput);
        }
        let m2 = if self.m2 < 0.0 { 0.0 } else { self.m2 };
        Ok(Summary {
            count: self.count,
            mean: self.mean,
            min: self.min,
            max: self.max,
            population_variance: m2 / self.count as f64,
            sample_variance: if self.count > 1 {
                Some(m2 / (self.count - 1) as f64)
            } else {
                None
            },
        })
    }
}
