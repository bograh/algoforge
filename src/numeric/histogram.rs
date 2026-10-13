//! Equal-width histograms.

/// Spans narrower than this are treated as a single value.
const EPSILON: f64 = 1e-12;

/// Counts `values` into `bins` equal-width bins spanning the data's minimum and maximum.
///
/// The maximum falls into the last bin. Returns `None` for empty input or zero bins.
pub fn histogram(values: &[f64], bins: usize) -> Option<Vec<usize>> {
    if bins == 0 {
        return None;
    }
    let mut lo = *values.first()?;
    let mut hi = lo;
    for &x in values {
        lo = lo.min(x);
        hi = hi.max(x);
    }
    let span = hi - lo;
    let mut counts = vec![0; bins];
    for &x in values {
        let index = if span < EPSILON {
            0
        } else {
            (((x - lo) / span) * bins as f64) as usize
        };
        counts[index.min(bins - 1)] += 1;
    }
    Some(counts)
}
