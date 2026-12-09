//! Dependency-free benchmark harness. Emits CSV to stdout. No claimed results.
use bulkmath::{kernels::*, prelude::*};
use std::{
    hint::black_box,
    time::{Duration, Instant},
};

fn measure(mut f: impl FnMut(), repeats: usize) -> (f64, f64) {
    for _ in 0..3 {
        f();
    }
    let mut samples = [0.0_f64; 7];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..repeats {
            f();
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / repeats as f64;
    }
    samples.sort_by(f64::total_cmp);
    (samples[3], samples[0])
}
fn report(name: &str, n: usize, bytes_per_item: usize, mut f: impl FnMut()) {
    let mut repeats = 1;
    loop {
        let start = Instant::now();
        for _ in 0..repeats {
            f();
        }
        if start.elapsed() >= Duration::from_millis(15) || repeats >= 1 << 20 {
            break;
        }
        repeats *= 2;
    }
    let (median, min) = measure(f, repeats);
    // Decimal GB/s, logical bytes (not measured DRAM traffic).
    let bandwidth = (n * bytes_per_item) as f64 / median;
    println!(
        "{name},{n},{repeats},{median:.3},{min:.3},{:.4},{bandwidth:.4}",
        median / n as f64
    );
}
fn main() {
    eprintln!(
        "arch={}, avx={}, neon={}, auto_threshold={}",
        std::env::consts::ARCH,
        is_available(Backend::Avx),
        is_available(Backend::Neon),
        AUTO_SIMD_MIN_LEN
    );
    println!("case,elements,repeats,median_ns,min_ns,ns_per_element,logical_gb_per_s");
    for n in [8_usize, 64, 128, 1024, 16_384, 262_144, 1_048_576] {
        let a: Vec<f64> = (0..n).map(|i| (i % 101) as f64 / 7.0).collect();
        let b: Vec<f64> = (0..n).map(|i| (i % 57) as f64 / 5.0).collect();
        let mut out = vec![0.0; n];
        let expr = a
            .math()
            .add(&b)
            .mul_scalar(2.0)
            .sub_scalar(5.0)
            .div_scalar(3.0);
        let expected: Vec<_> = a
            .iter()
            .zip(&b)
            .map(|(&x, &y)| ((x + y) * 2.0 - 5.0) / 3.0)
            .collect();
        assert_eq!(expr.eval().unwrap(), expected);
        report("fused_preallocated", n, 24, || {
            expr.eval_into(black_box(&mut out)).unwrap();
            black_box(&out);
        });
        report("fused_alloc", n, 24, || {
            black_box(expr.eval().unwrap());
        });
        report("hand_loop_preallocated", n, 24, || {
            for ((&x, &y), dst) in black_box(&a)
                .iter()
                .zip(black_box(&b))
                .zip(black_box(&mut out))
            {
                *dst = ((x + y) * 2.0 - 5.0) / 3.0;
            }
            black_box(&out);
        });
        report("iterator_alloc", n, 24, || {
            let v: Vec<_> = black_box(&a)
                .iter()
                .zip(black_box(&b))
                .map(|(&x, &y)| ((x + y) * 2.0 - 5.0) / 3.0)
                .collect();
            black_box(v);
        });
        report("eager_alloc", n, 72, || {
            let x: Vec<_> = black_box(&a)
                .iter()
                .zip(black_box(&b))
                .map(|(&x, &y)| x + y)
                .collect();
            let x: Vec<_> = x.iter().map(|x| x * 2.0).collect();
            let x: Vec<_> = x.iter().map(|x| x - 5.0).collect();
            let x: Vec<_> = x.iter().map(|x| x / 3.0).collect();
            black_box(x);
        });
        report("fused_sum", n, 16, || {
            black_box(expr.sum().unwrap());
        });
        for backend in [Backend::Scalar, Backend::Auto, Backend::Avx, Backend::Neon] {
            if !is_available(backend) {
                continue;
            }
            let name = format!("affine_{backend:?}");
            report(&name, n, 16, || {
                affine_f64_into(black_box(&a), 2.0, 1.0, black_box(&mut out), backend).unwrap();
                black_box(&out);
            });
            let name = format!("add_{backend:?}");
            report(&name, n, 24, || {
                add_f64_into(black_box(&a), black_box(&b), black_box(&mut out), backend).unwrap();
                black_box(&out);
            });
        }
    }
}
