//! Ordinary least squares linear regression.
//!
//! Fits a straight line `y = intercept + slope * x` that minimises the sum of
//! squared vertical residuals. The slope is the covariance of `x` and `y` divided
//! by the variance of `x`, and the line always passes through the point of means.
//! Centring both variables before summing keeps the arithmetic accurate when the
//! `x` values are large.
//!
//! [`LinearFit::r_squared`] reports how much of the variation in `y` the line
//! explains, from 0 (no better than the mean) to 1 (every point on the line).
//!
//! - Time: O(n) for the fit and for each `r_squared` call
//! - Space: O(1)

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

    /// Coefficient of determination of this fit on the data `(x, y)`.
    ///
    /// Returns `None` if the slices differ in length, are empty, or `y` is
    /// constant (the total variance is then zero).
    ///
    /// # Examples
    ///
    /// ```
    /// use algoforge::numeric::linear_regression::linear_regression;
    ///
    /// let x = [0.0, 1.0, 2.0, 3.0];
    /// let y = [1.0, 3.0, 5.0, 7.0];
    /// let fit = linear_regression(&x, &y).unwrap();
    /// assert!((fit.r_squared(&x, &y).unwrap() - 1.0).abs() < 1e-12);
    /// ```
    pub fn r_squared(&self, x: &[f64], y: &[f64]) -> Option<f64> {
        if x.len() != y.len() || x.is_empty() {
            return None;
        }
        let mean_y = y.iter().sum::<f64>() / y.len() as f64;
        let ss_total: f64 = y.iter().map(|&yi| (yi - mean_y).powi(2)).sum();
        if ss_total == 0.0 {
            return None;
        }
        let ss_residual: f64 = x
            .iter()
            .zip(y)
            .map(|(&xi, &yi)| (yi - self.predict(xi)).powi(2))
            .sum();
        Some(1.0 - ss_residual / ss_total)
    }
}

/// Fits `y = intercept + slope * x` by ordinary least squares.
///
/// Returns `None` if the slices differ in length, contain fewer than two points,
/// or the `x` values are constant, or constant to within rounding relative to
/// their magnitude (the slope is then undefined).
///
/// # Examples
///
/// ```
/// use algoforge::numeric::linear_regression::linear_regression;
///
/// let fit = linear_regression(&[0.0, 1.0, 2.0], &[1.0, 3.0, 5.0]).unwrap();
/// assert!((fit.slope - 2.0).abs() < 1e-12);
/// assert!((fit.predict(10.0) - 21.0).abs() < 1e-12);
/// assert!(linear_regression(&[1.0, 1.0], &[2.0, 3.0]).is_none());
/// ```
pub fn linear_regression(x: &[f64], y: &[f64]) -> Option<LinearFit> {
    if x.len() != y.len() || x.len() < 2 {
        return None;
    }
    let n = x.len() as f64;
    let mean_x = x.iter().sum::<f64>() / n;
    let mean_y = y.iter().sum::<f64>() / n;
    let sxx: f64 = x.iter().map(|&xi| (xi - mean_x).powi(2)).sum();
    let magnitude = x.iter().fold(1.0_f64, |acc, &xi| acc.max(xi.abs()));
    if sxx <= 1e-24 * n * magnitude * magnitude {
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

    #[test]
    fn near_constant_x_gives_none() {
        // The spread is at the level of rounding error for x near 1.
        let x = [1.0, 1.0 + 1e-15, 1.0 + 2e-15];
        assert_eq!(linear_regression(&x, &[1.0, 2.0, 3.0]), None);
    }

    #[test]
    fn r_squared_is_one_for_exact_fit() {
        let x = [0.0, 1.0, 2.0, 3.0];
        let y = [1.0, 3.0, 5.0, 7.0];
        let fit = linear_regression(&x, &y).unwrap();
        assert!(close(fit.r_squared(&x, &y).unwrap(), 1.0));
    }

    #[test]
    fn r_squared_reflects_noise() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        let y = [2.8, 3.4, 4.2, 5.1, 5.5];
        let fit = linear_regression(&x, &y).unwrap();
        let r2 = fit.r_squared(&x, &y).unwrap();
        assert!(r2 > 0.98 && r2 < 1.0);
    }

    #[test]
    fn r_squared_needs_varying_y() {
        let fit = LinearFit {
            intercept: 1.0,
            slope: 0.0,
        };
        assert_eq!(fit.r_squared(&[1.0, 2.0], &[5.0, 5.0]), None);
    }
}
