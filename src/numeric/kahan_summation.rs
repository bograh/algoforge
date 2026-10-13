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
        Self::default()
    }

    /// Adds `value` to the running total.
    pub fn push(&mut self, value: f64) {
        // The compensation holds what the previous add lost; feed it back in first.
        let y = value - self.compensation;
        let t = self.sum + y;
        self.compensation = (t - self.sum) - y;
        self.sum = t;
    }

    /// Returns the current total.
    pub fn value(&self) -> f64 {
        self.sum
    }
}

/// Sums `values` with Kahan compensation. Returns `0.0` for an empty slice.
pub fn sum(values: &[f64]) -> f64 {
    let mut acc = KahanSum::new();
    for &v in values {
        acc.push(v);
    }
    acc.value()
}

/// Returns the compensated arithmetic mean, or `None` for an empty slice.
pub fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    Some(sum(values) / values.len() as f64)
}
