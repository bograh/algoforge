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
    pub fn predict(&self, _x: f64) -> f64 {
        todo!()
    }
}

/// Fits `y = intercept + slope * x` by ordinary least squares.
///
/// Returns `None` if the slices differ in length, contain fewer than two points,
/// or every `x` is the same value (the slope is then undefined).
pub fn linear_regression(_x: &[f64], _y: &[f64]) -> Option<LinearFit> {
    todo!()
}
