//! Ordinary least squares linear regression.

/// A fitted line `y = intercept + slope * x`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinearFit {
    /// Value of `y` at `x = 0`.
    pub intercept: f64,
    /// Change in `y` per unit change in `x`.
    pub slope: f64,
}

impl LinearFit {
    /// Evaluates the fitted line at `x`.
    pub fn predict(&self, x: f64) -> f64 {
        self.intercept + self.slope * x
    }
}

/// Fits `y = intercept + slope * x` by ordinary least squares.
///
/// Returns `None` if the slices differ in length, contain fewer than two points,
/// or every `x` is the same value (the slope is then undefined).
pub fn linear_regression(x: &[f64], y: &[f64]) -> Option<LinearFit> {
    if x.len() != y.len() || x.len() < 2 {
        return None;
    }
    let n = x.len() as f64;
    let mean_x = x.iter().sum::<f64>() / n;
    let mean_y = y.iter().sum::<f64>() / n;
    let sxx: f64 = x.iter().map(|&xi| (xi - mean_x).powi(2)).sum();
    if sxx == 0.0 {
        return None;
    }
    let sxy: f64 = x
        .iter()
        .zip(y)
        .map(|(&xi, &yi)| (xi - mean_x) * (yi - mean_y))
        .sum();
    let slope = sxy / sxx;
    Some(LinearFit {
        intercept: mean_y - slope * mean_x,
        slope,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn recovers_exact_line() {
        let x = [0.0, 1.0, 2.0, 3.0, 4.0];
        let y: Vec<f64> = x.iter().map(|&v| 2.0 * v + 1.0).collect();
        let fit = linear_regression(&x, &y).unwrap();
        assert!(close(fit.slope, 2.0));
        assert!(close(fit.intercept, 1.0));
    }

    #[test]
    fn predict_evaluates_the_line() {
        let fit = LinearFit {
            intercept: 1.0,
            slope: 2.0,
        };
        assert!(close(fit.predict(10.0), 21.0));
    }

    #[test]
    fn negative_slope() {
        let fit = linear_regression(&[1.0, 2.0, 3.0], &[10.0, 8.0, 6.0]).unwrap();
        assert!(close(fit.slope, -2.0));
        assert!(close(fit.intercept, 12.0));
    }

    #[test]
    fn noisy_data_gives_least_squares_line() {
        // Hand-checked OLS result: slope 0.71, intercept 2.07.
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        let y = [2.8, 3.4, 4.2, 5.1, 5.5];
        let fit = linear_regression(&x, &y).unwrap();
        assert!(close(fit.slope, 0.71));
        assert!(close(fit.intercept, 2.07));
    }

    #[test]
    fn mismatched_lengths_give_none() {
        assert_eq!(linear_regression(&[1.0, 2.0], &[1.0]), None);
    }

    #[test]
    fn fewer_than_two_points_give_none() {
        assert_eq!(linear_regression(&[1.0], &[1.0]), None);
        assert_eq!(linear_regression(&[], &[]), None);
    }

    #[test]
    fn constant_x_gives_none() {
        assert_eq!(linear_regression(&[2.0, 2.0, 2.0], &[1.0, 2.0, 3.0]), None);
    }
}
