//! Variance of a sample of real numbers.

/// Returns the population variance of `data`, or `None` if `data` is empty.
pub fn variance(data: &[f64]) -> Option<f64> {
    if data.is_empty() {
        return None;
    }
    let n = data.len() as f64;
    let mean = data.iter().sum::<f64>() / n;
    let squared_deviations: f64 = data.iter().map(|x| (x - mean).powi(2)).sum();
    Some(squared_deviations / n)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-12;

    #[test]
    fn empty_input_has_no_variance() {
        assert_eq!(variance(&[]), None);
    }

    #[test]
    fn single_value_has_zero_variance() {
        assert_eq!(variance(&[42.0]), Some(0.0));
    }

    #[test]
    fn constant_data_has_zero_variance() {
        assert_eq!(variance(&[3.5, 3.5, 3.5]), Some(0.0));
    }

    #[test]
    fn textbook_example() {
        let data = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
        let v = variance(&data).unwrap();
        assert!((v - 4.0).abs() < EPS);
    }

    #[test]
    fn is_invariant_under_shift() {
        let base = variance(&[1.0, 2.0, 3.0, 4.0]).unwrap();
        let shifted = variance(&[101.0, 102.0, 103.0, 104.0]).unwrap();
        assert!((base - shifted).abs() < EPS);
    }
}
