//! Lagrange polynomial interpolation.

/// Evaluates at `x` the unique polynomial of degree below `xs.len()` that passes
/// through the points `(xs[i], ys[i])`.
///
/// Returns `None` if the slices are empty or differ in length.
pub fn lagrange_interpolate(xs: &[f64], ys: &[f64], x: f64) -> Option<f64> {
    if xs.is_empty() || xs.len() != ys.len() {
        return None;
    }
    let mut total = 0.0;
    for (i, (&xi, &yi)) in xs.iter().zip(ys).enumerate() {
        let mut term = yi;
        for (j, &xj) in xs.iter().enumerate() {
            if i != j {
                term *= (x - xj) / (xi - xj);
            }
        }
        total += term;
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_or_mismatched_input_gives_none() {
        assert_eq!(lagrange_interpolate(&[], &[], 0.0), None);
        assert_eq!(lagrange_interpolate(&[0.0, 1.0], &[1.0], 0.0), None);
    }

    #[test]
    fn single_point_is_constant() {
        assert_eq!(lagrange_interpolate(&[2.0], &[7.0], 100.0), Some(7.0));
    }

    #[test]
    fn reproduces_the_data_points() {
        let xs = [0.0, 1.0, 3.0];
        let ys = [2.0, -1.0, 5.0];
        for (&x, &y) in xs.iter().zip(&ys) {
            let v = lagrange_interpolate(&xs, &ys, x).unwrap();
            assert!((v - y).abs() < 1e-12);
        }
    }

    #[test]
    fn recovers_a_quadratic_between_nodes() {
        // Three samples of y = x^2 determine that parabola exactly.
        let xs = [0.0, 1.0, 2.0];
        let ys = [0.0, 1.0, 4.0];
        let v = lagrange_interpolate(&xs, &ys, 1.5).unwrap();
        assert!((v - 2.25).abs() < 1e-12);
    }

    #[test]
    fn extrapolates_linear_data() {
        let v = lagrange_interpolate(&[0.0, 1.0], &[1.0, 3.0], 4.0).unwrap();
        assert!((v - 9.0).abs() < 1e-12);
    }

    #[test]
    fn order_of_points_does_not_matter() {
        let a = lagrange_interpolate(&[0.0, 1.0, 2.0], &[1.0, 0.0, 5.0], 0.5).unwrap();
        let b = lagrange_interpolate(&[2.0, 0.0, 1.0], &[5.0, 1.0, 0.0], 0.5).unwrap();
        assert!((a - b).abs() < 1e-12);
    }
}
