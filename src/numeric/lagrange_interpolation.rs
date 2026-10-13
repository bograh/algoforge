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
