//! Kahan compensated summation.

/// A running sum that carries a compensation term for the low-order bits lost on each add.
#[derive(Debug, Clone, Default)]
pub struct KahanSum {
    sum: f64,
    compensation: f64,
}

impl KahanSum {
    /// Creates an empty sum.
    pub fn new() -> Self {
        todo!()
    }

    /// Adds `value` to the running total.
    pub fn push(&mut self, _value: f64) {
        todo!()
    }

    /// Returns the current total.
    pub fn value(&self) -> f64 {
        todo!()
    }
}

/// Sums `values` with Kahan compensation. Returns `0.0` for an empty slice.
pub fn sum(_values: &[f64]) -> f64 {
    todo!()
}

/// Returns the compensated arithmetic mean, or `None` for an empty slice.
pub fn mean(_values: &[f64]) -> Option<f64> {
    todo!()
}
