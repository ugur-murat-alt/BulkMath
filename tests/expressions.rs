use bulkmath::{prelude::*, ArithmeticError, Error, Source};
use std::collections::{LinkedList, VecDeque};

#[test]
fn fused_expression_and_output_modes() {
    let a = vec![1_i32, 2, 3, 4];
    let b = [5, 6, 7, 8];
    let expr = a.math().add(&b).mul_scalar(2).sub_scalar(3);
    assert_eq!(expr.eval().unwrap(), [9, 13, 17, 21]);
    assert_eq!(expr.sum().unwrap(), 60);
    let mut out = [0; 4];
    expr.eval_into(&mut out).unwrap();
    assert_eq!(out, [9, 13, 17, 21]);
    expr.eval_into_atomic(&mut out).unwrap();
    assert_eq!(expr.cumsum().unwrap(), [9, 22, 39, 60]);
    assert_eq!(expr.min_max().unwrap(), (9, 21));
    assert_eq!(a.math().mul(&b).sum().unwrap(), 70);
}

#[test]
fn expression_composition_and_masks() {
    let a = [1, 2, 3];
    let b = [10, 20, 30];
    let c = [2, 3, 4];
    let expr = a.math().mul_expr(b.math().add(&c));
    assert_eq!(expr.eval().unwrap(), [12, 46, 102]);
    assert_eq!(expr.gt_scalar(20).count_true().unwrap(), 2);
    assert_eq!(
        a.math().map(|x| x as f64 * 0.5).eval().unwrap(),
        [0.5, 1.0, 1.5]
    );
    assert_eq!(a.math().le_scalar(2).eval().unwrap(), [true, true, false]);
    assert_eq!(a.math().minimum(&c).eval().unwrap(), a);
}

#[test]
fn shape_errors_never_write() {
    let a = [1, 2, 3];
    let b = [1, 2];
    let err = Error::LengthMismatch {
        expected: 3,
        actual: 2,
    };
    let mut out = [99; 3];
    assert_eq!(a.math().add(&b).mul_scalar(5).eval_into(&mut out), Err(err));
    assert_eq!(out, [99; 3]);
    assert_eq!(a.math().eval_into(&mut out[..2]), Err(err));
    assert_eq!(out, [99; 3]);
    assert_eq!(a.math().add_expr(b.math().add_scalar(2)).sum(), Err(err));
}

#[test]
fn overflow_policies_and_transactional_output() {
    let a = [1_i8, 127, 2];
    let expr = a.math().add_scalar(1);
    let err = Error::Arithmetic {
        index: 1,
        kind: ArithmeticError::Overflow,
    };
    assert_eq!(expr.eval(), Err(err));
    assert_eq!(expr.eval_with::<Wrapping>().unwrap(), [2, -128, 3]);
    assert_eq!(expr.eval_with::<Saturating>().unwrap(), [2, 127, 3]);
    let mut out = [99; 3];
    assert_eq!(expr.eval_into(&mut out), Err(err));
    assert_eq!(out, [2, 99, 99]);
    let mut atomic = [99; 3];
    assert_eq!(expr.eval_into_atomic(&mut atomic), Err(err));
    assert_eq!(atomic, [99; 3]);
}

#[test]
fn integer_edge_cases() {
    let min = [i32::MIN];
    let overflow = Error::Arithmetic {
        index: 0,
        kind: ArithmeticError::Overflow,
    };
    assert_eq!(min.math().neg().eval(), Err(overflow));
    assert_eq!(min.math().abs().eval(), Err(overflow));
    assert_eq!(min.math().div_scalar(-1).eval(), Err(overflow));
    assert_eq!(min.math().rem_scalar(-1).eval(), Err(overflow));
    assert_eq!(
        min.math().div_scalar(-1).eval_with::<Saturating>().unwrap(),
        [i32::MAX]
    );
    assert_eq!(
        min.math().div_scalar(-1).eval_with::<Wrapping>().unwrap(),
        [i32::MIN]
    );
    assert_eq!(
        min.math().rem_scalar(-1).eval_with::<Wrapping>().unwrap(),
        [0]
    );
    let zero = Error::Arithmetic {
        index: 0,
        kind: ArithmeticError::DivisionByZero,
    };
    assert_eq!(
        min.math().div_scalar(0).eval_with::<Saturating>(),
        Err(zero)
    );
    assert_eq!(min.math().rem_scalar(0).eval_with::<Wrapping>(), Err(zero));
    assert_eq!(
        [0_u8].math().sub_scalar(1).eval_with::<Wrapping>().unwrap(),
        [255]
    );
    assert_eq!(
        [0_u8]
            .math()
            .sub_scalar(1)
            .eval_with::<Saturating>()
            .unwrap(),
        [0]
    );
    assert_eq!(
        [200_u8, 100].math().sum(),
        Err(Error::Arithmetic {
            index: 1,
            kind: ArithmeticError::Overflow
        })
    );
}

#[test]
fn all_primitive_numeric_types() {
    macro_rules! verify {
        ($($t:ty),*) => {$(
            let data = [1 as $t, 2 as $t, 3 as $t];
            assert_eq!(data.math().add_scalar(2 as $t).mul_scalar(3 as $t).eval().unwrap(), [9 as $t, 12 as $t, 15 as $t]);
        )*};
    }
    verify!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64);
}

#[test]
fn existing_collections_and_custom_source() {
    let slice: &[i32] = &[1, 2, 3];
    let boxed: Box<[i32]> = vec![1, 2, 3].into_boxed_slice();
    let mut deque = VecDeque::with_capacity(4);
    deque.extend([99, 99, 1, 2]);
    deque.pop_front();
    deque.pop_front();
    deque.push_back(3);
    assert_eq!(
        slice.math().add(&boxed).add(&deque).eval().unwrap(),
        [3, 6, 9]
    );
    let list: LinkedList<i32> = [1, 2, 3].into_iter().collect();
    assert_eq!(
        list.iter()
            .copied()
            .math_stream()
            .mul_scalar(2)
            .add_scalar(1)
            .collect_vec()
            .unwrap(),
        [3, 5, 7]
    );
    struct RangeSource(usize);
    impl Source for RangeSource {
        type Item = usize;
        fn len(&self) -> usize {
            self.0
        }
        fn at(&self, i: usize) -> usize {
            i
        }
    }
    assert_eq!(RangeSource(5).math().sum().unwrap(), 10);
}

#[test]
fn streams_and_in_place() {
    let result = (0_i32..100).math_stream().mul_scalar(2).sum().unwrap();
    assert_eq!(result, 9900);
    let err = Error::Arithmetic {
        index: 1,
        kind: ArithmeticError::Overflow,
    };
    assert_eq!(
        [1_i8, 127].into_iter().math_stream().add_scalar(1).sum(),
        Err(err)
    );
    assert_eq!(
        [1_i8, 127]
            .into_iter()
            .math_stream_with::<Wrapping>()
            .add_scalar(1)
            .collect_vec()
            .unwrap(),
        [2, -128]
    );
    let mut data = [1_i8, 127, 2];
    assert_eq!(data.math_mut().add_scalar(1), Err(err));
    assert_eq!(data, [2, 127, 2]);
    data.math_mut().mul_scalar_with::<Saturating>(2).unwrap();
    assert_eq!(data, [4, 127, 4]);
    let mut boxed = vec![2, 4].into_boxed_slice();
    boxed.math_mut().div_scalar(2).unwrap();
    assert_eq!(&*boxed, &[1, 2]);
}

#[test]
fn empty_inputs() {
    let a: [i32; 0] = [];
    assert_eq!(a.math().eval().unwrap(), []);
    assert_eq!(a.math().sum().unwrap(), 0);
    assert_eq!(a.math().product().unwrap(), 1);
    assert_eq!(a.math().min_max(), Err(Error::EmptyInput));
    assert_eq!(a.math().cumsum().unwrap(), []);
    let a: [f64; 0] = [];
    assert_eq!(a.math().stats(), Err(Error::EmptyInput));
    assert_eq!(a.math().mean(), Err(Error::EmptyInput));
}

#[test]
fn floats_ieee_and_signed_zero() {
    let values = [0.0_f64, -0.0, 1.0];
    let (lo, hi) = values[..2].math().min_max().unwrap();
    assert!(lo.is_sign_negative());
    assert!(hi.is_sign_positive());
    let result = values.math().div_scalar(0.0).eval().unwrap();
    assert!(result[0].is_nan() && result[1].is_nan() && result[2].is_infinite());
    let (lo, hi) = [1.0_f64, f64::NAN].math().min_max().unwrap();
    assert!(lo.is_nan() && hi.is_nan());
    assert_eq!([f64::NAN].math().gt_scalar(1.0).eval().unwrap(), [false]);
}

#[cfg(feature = "std")]
#[test]
fn transcendental_operations() {
    let a = [1.0_f64, 4.0, 9.0];
    let result = a
        .math()
        .sqrt()
        .add_scalar(1.0)
        .powf_scalar(2.0)
        .eval()
        .unwrap();
    for (actual, expected) in result.into_iter().zip([4.0, 9.0, 16.0]) {
        assert!((actual - expected).abs() < 1e-12);
    }
    assert!(([1.0_f64].math().ln().exp().sum().unwrap() - 1.0).abs() < 1e-12);
}

#[test]
fn generated_fused_matches_reference() {
    for len in [0, 1, 3, 7, 8, 9, 127, 128, 129, 2049] {
        let a: Vec<i32> = (0..len).map(|i| (i * 17 % 127) - 63).collect();
        let b: Vec<i32> = (0..len).map(|i| (i * 31 % 97) - 48).collect();
        let expected: Vec<_> = a
            .iter()
            .zip(&b)
            .map(|(&a, &b)| ((a + b) * 3 - 7) / 2)
            .collect();
        assert_eq!(
            a.math()
                .add(&b)
                .mul_scalar(3)
                .sub_scalar(7)
                .div_scalar(2)
                .eval()
                .unwrap(),
            expected
        );
    }
}
