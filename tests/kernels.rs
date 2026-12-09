use bulkmath::{kernels::*, Error};

#[test]
fn shape_errors_and_auto_threshold() {
    let mut out = [99.0_f32; 3];
    assert_eq!(
        add_f32_into(&[1.0, 2.0, 3.0], &[1.0], &mut out, Backend::Auto),
        Err(Error::LengthMismatch {
            expected: 3,
            actual: 1
        })
    );
    assert_eq!(out, [99.0; 3]);
    assert_eq!(resolve_backend(Backend::Auto, 0).unwrap(), Backend::Scalar);
    assert!(is_available(resolve_backend(Backend::Auto, 10000).unwrap()));
}

macro_rules! differential {
    ($name:ident, $ty:ty, $affine:ident, $($kernel:ident),+) => {
        #[test]
        fn $name() {
            let kernels: &[fn(&[$ty], &[$ty], &mut [$ty], Backend) -> bulkmath::Result<()>] = &[$($kernel),+];
            for n in [0, 1, 2, 3, 4, 7, 8, 9, 15, 16, 17, 127, 128, 129, 257, 1025] {
                let a: Vec<$ty> = (0..n + 1).map(|i| i as $ty * 0.25 - 10.0).collect();
                let b: Vec<$ty> = (0..n + 1).map(|i| i as $ty * 0.125 + 0.5).collect();
                // Deliberately offset start to exercise unaligned SIMD addresses.
                let a = &a[1..];
                let b = &b[1..];
                for requested in [Backend::Auto, Backend::Avx, Backend::Neon] {
                    let mut reference = vec![0.0 as $ty; n];
                    let mut storage = vec![-999.0 as $ty; n + 2];
                    for k in kernels {
                        k(a, b, &mut reference, Backend::Scalar).unwrap();
                        let result = k(a, b, &mut storage[1..n + 1], requested);
                        if is_available(requested) {
                            result.unwrap();
                            assert_eq!(&storage[1..n + 1], &reference);
                        } else { assert_eq!(result, Err(Error::UnsupportedBackend)); }
                        assert_eq!(storage[0], -999.0);
                        assert_eq!(storage[n + 1], -999.0);
                    }
                    $affine(a, 2.0, 1.0, &mut reference, Backend::Scalar).unwrap();
                    let result = $affine(a, 2.0, 1.0, &mut storage[1..n + 1], requested);
                    if is_available(requested) {
                        result.unwrap();
                        assert_eq!(&storage[1..n + 1], &reference);
                    } else { assert_eq!(result, Err(Error::UnsupportedBackend)); }
                }
            }
        }
    };
}
differential!(
    f32_backend_equivalence,
    f32,
    affine_f32_into,
    add_f32_into,
    sub_f32_into,
    mul_f32_into,
    div_f32_into
);
differential!(
    f64_backend_equivalence,
    f64,
    affine_f64_into,
    add_f64_into,
    sub_f64_into,
    mul_f64_into,
    div_f64_into
);

#[test]
fn nonfinite_and_signed_zero() {
    let a = [
        0.0_f64,
        -0.0,
        1.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        3.0,
        4.0,
        5.0,
    ];
    let b = [0.0_f64, 1.0, 0.0, 0.0, 1.0, f64::INFINITY, 2.0, 2.0, 2.0];
    let mut expected = [0.0; 9];
    div_f64_into(&a, &b, &mut expected, Backend::Scalar).unwrap();
    for backend in [Backend::Auto, Backend::Avx, Backend::Neon] {
        if !is_available(backend) {
            continue;
        }
        let mut out = [0.0; 9];
        div_f64_into(&a, &b, &mut out, backend).unwrap();
        for (&x, &y) in out.iter().zip(&expected) {
            if y.is_nan() {
                assert!(x.is_nan());
            } else {
                assert_eq!(x.to_bits(), y.to_bits());
            }
        }
    }
}
