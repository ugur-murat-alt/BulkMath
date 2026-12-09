use bulkmath::{prelude::*, rolling::*, ArithmeticError, Error};

#[test]
fn welford_known_values() {
    let s = [2.0_f64, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]
        .math()
        .stats()
        .unwrap();
    assert_eq!(s.count, 8);
    assert!((s.mean - 5.0).abs() < 1e-12);
    assert!((s.population_variance - 4.0).abs() < 1e-12);
    assert!((s.sample_variance.unwrap() - 32.0 / 7.0).abs() < 1e-12);
    assert_eq!((s.min, s.max), (2.0, 9.0));
    let s = [9.0_f32].math().stats().unwrap();
    assert_eq!(s.sample_variance, None);
    assert_eq!(s.population_variance, 0.0);
}

#[test]
fn finite_only_stats_and_rolling() {
    let e = Error::Arithmetic {
        index: 1,
        kind: ArithmeticError::NonFinite,
    };
    assert_eq!([1.0_f64, f64::NAN].math().stats(), Err(e));
    assert_eq!([1.0_f64, f64::INFINITY].math().mean(), Err(e));
    assert_eq!(rolling_mean(&[1.0, f64::NAN], 1), Err(e));
    assert_eq!(rolling_min(&[1.0, f64::INFINITY], 2), Err(e));
    assert_eq!(
        rolling_sum(&[f64::MAX, f64::MAX], 2),
        Err(Error::Arithmetic {
            index: 1,
            kind: ArithmeticError::Overflow
        })
    );
}

#[test]
fn rolling_windows_known_values() {
    let a = [1.0, 5.0, 2.0, 4.0, -1.0];
    assert_eq!(rolling_sum(&a, 2).unwrap(), [6.0, 7.0, 6.0, 3.0]);
    assert_eq!(rolling_mean(&a, 2).unwrap(), [3.0, 3.5, 3.0, 1.5]);
    assert_eq!(rolling_min(&a, 3).unwrap(), [1.0, 2.0, -1.0]);
    assert_eq!(rolling_max(&a, 3).unwrap(), [5.0, 5.0, 4.0]);
    assert_eq!(rolling_mean(&a, 1).unwrap(), a);
    assert_eq!(rolling_min(&a, 5).unwrap(), [-1.0]);
    assert_eq!(rolling_max(&a, 0), Err(Error::InvalidWindow { window: 0 }));
    assert_eq!(rolling_max(&a, 6), Err(Error::InvalidWindow { window: 6 }));
    assert_eq!(rolling_sum(&[], 1), Err(Error::InvalidWindow { window: 1 }));
}

#[test]
fn rolling_matches_naive_windows() {
    let data: Vec<f64> = (0..123).map(|i| ((i * 23 % 79) - 39) as f64).collect();
    for w in 1..=data.len() {
        let sum: Vec<_> = data.windows(w).map(|x| x.iter().sum::<f64>()).collect();
        let min: Vec<_> = data
            .windows(w)
            .map(|x| x.iter().copied().fold(f64::INFINITY, f64::min))
            .collect();
        let max: Vec<_> = data
            .windows(w)
            .map(|x| x.iter().copied().fold(f64::NEG_INFINITY, f64::max))
            .collect();
        assert_eq!(rolling_sum(&data, w).unwrap(), sum);
        assert_eq!(rolling_min(&data, w).unwrap(), min);
        assert_eq!(rolling_max(&data, w).unwrap(), max);
    }
}
