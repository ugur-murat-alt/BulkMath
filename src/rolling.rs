//! Complete, finite-only rolling windows; no implicit padding or NaN skipping.
use crate::error::reserve_vec;
use crate::{ArithmeticError, Error, Result};
use alloc::{collections::VecDeque, vec::Vec};

fn output_len(len: usize, window: usize) -> Result<usize> {
    if window == 0 || window > len {
        Err(Error::InvalidWindow { window })
    } else {
        Ok(len - window + 1)
    }
}
fn finite(x: f64, i: usize) -> Result<f64> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(ArithmeticError::NonFinite.at(i))
    }
}
fn finite_sum(x: f64, i: usize) -> Result<f64> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(ArithmeticError::Overflow.at(i))
    }
}

/// O(n) time, O(1) auxiliary state plus output. Incremental sums can accumulate
/// rounding error; this is not a compensated or exact summation algorithm.
pub fn rolling_sum(values: &[f64], window: usize) -> Result<Vec<f64>> {
    rolling_total(values, window, false)
}
pub fn rolling_mean(values: &[f64], window: usize) -> Result<Vec<f64>> {
    rolling_total(values, window, true)
}
fn rolling_total(values: &[f64], window: usize, mean: bool) -> Result<Vec<f64>> {
    let mut out = reserve_vec(output_len(values.len(), window)?)?;
    let mut total = 0.0;
    for (i, &value) in values.iter().enumerate() {
        let value = finite(value, i)?;
        if i >= window {
            total = finite_sum(total - values[i - window], i)?;
        }
        total = finite_sum(total + value, i)?;
        if i + 1 >= window {
            out.push(if mean { total / window as f64 } else { total });
        }
    }
    Ok(out)
}

/// O(n) amortized time, O(window) auxiliary state, with a monotone deque.
pub fn rolling_min(values: &[f64], window: usize) -> Result<Vec<f64>> {
    rolling_extreme(values, window, false)
}
pub fn rolling_max(values: &[f64], window: usize) -> Result<Vec<f64>> {
    rolling_extreme(values, window, true)
}
fn rolling_extreme(values: &[f64], window: usize, max: bool) -> Result<Vec<f64>> {
    let mut out = reserve_vec(output_len(values.len(), window)?)?;
    let mut deque: VecDeque<usize> = VecDeque::new();
    deque
        .try_reserve(window)
        .map_err(|_| Error::AllocationFailed)?;
    for (i, &value) in values.iter().enumerate() {
        finite(value, i)?;
        if i >= window {
            while deque.front().is_some_and(|&j| j <= i - window) {
                deque.pop_front();
            }
        }
        while let Some(&j) = deque.back() {
            let order = values[j].total_cmp(&value);
            if (max && order.is_le()) || (!max && order.is_ge()) {
                deque.pop_back();
            } else {
                break;
            }
        }
        deque.push_back(i);
        if i + 1 >= window {
            out.push(values[*deque.front().expect("nonempty after push")]);
        }
    }
    Ok(out)
}
