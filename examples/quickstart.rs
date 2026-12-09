use bulkmath::{kernels, prelude::*, rolling, Result};
use std::collections::{LinkedList, VecDeque};

fn main() -> Result<()> {
    let a = vec![1.0_f64, 2.0, 3.0, 4.0];
    let b = [2.0_f64, 3.0, 4.0, 5.0];
    let expr = a
        .math()
        .add(&b)
        .mul_scalar(2.0)
        .sub_scalar(5.0)
        .div_scalar(3.0);
    println!("fused output: {:?}", expr.eval()?);
    println!("fused sum: {}", expr.sum()?);
    let mut buffer = vec![0.0; a.len()];
    expr.eval_into(&mut buffer)?;
    println!("preallocated: {buffer:?}");
    kernels::affine_f64_into(&a, 2.0, 1.0, &mut buffer, kernels::Backend::Auto)?;
    println!("SIMD candidate: {buffer:?}");
    let deque = VecDeque::from([1, 2, 3]);
    println!("deque: {:?}", deque.math().mul_scalar(3).eval()?);
    let list: LinkedList<i32> = [1, 2, 3].into_iter().collect();
    println!(
        "stream sum: {}",
        list.iter().copied().math_stream().mul_scalar(2).sum()?
    );
    println!("stats: {:?}", a.math().stats()?);
    println!("rolling mean: {:?}", rolling::rolling_mean(&a, 2)?);
    let mut nums = [250_u8, 255];
    nums.math_mut().add_scalar_with::<Saturating>(10)?;
    println!("saturated: {nums:?}");
    Ok(())
}
