//! Min-max normalisation.

/// Spans narrower than this are treated as constant data.
const EPSILON: f64 = 1e-12;

/// Returns the smallest and largest value, or `None` for an empty slice.
pub fn min_max(values: &[f64]) -> Option<(f64, f64)> {
    let mut lo = *values.first()?;
    let mut hi = lo;
    for &x in values {
        lo = lo.min(x);
        hi = hi.max(x);
    }
    Some((lo, hi))
}

/// Scales `values` linearly into the range `[0, 1]`.
///
/// Returns `None` for an empty slice. A constant slice maps to all zeros.
pub fn normalize(values: &[f64]) -> Option<Vec<f64>> {
    let (lo, hi) = min_max(values)?;
    let span = hi - lo;
    if span < EPSILON {
        return Some(vec![0.0; values.len()]);
    }
    Some(values.iter().map(|&x| (x - lo) / span).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn empty_input_gives_none() {
        assert_eq!(min_max(&[]), None);
        assert_eq!(normalize(&[]), None);
    }

    #[test]
    fn finds_min_and_max() {
        assert_eq!(min_max(&[3.0, -2.5, 7.0, 0.0]), Some((-2.5, 7.0)));
    }

    #[test]
    fn scales_into_unit_interval() {
        let out = normalize(&[2.0, 4.0, 6.0]).unwrap();
        assert!(out.iter().zip([0.0, 0.5, 1.0]).all(|(a, b)| close(*a, b)));
    }

    #[test]
    fn handles_negative_values() {
        let out = normalize(&[-10.0, 0.0, 10.0]).unwrap();
        assert!(out.iter().zip([0.0, 0.5, 1.0]).all(|(a, b)| close(*a, b)));
    }

    #[test]
    fn constant_and_single_values_map_to_zero() {
        assert_eq!(normalize(&[5.0, 5.0, 5.0]), Some(vec![0.0; 3]));
        assert_eq!(normalize(&[42.0]), Some(vec![0.0]));
    }
}
