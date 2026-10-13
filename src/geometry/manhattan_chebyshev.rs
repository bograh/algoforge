//! Manhattan (L1) and Chebyshev (L-infinity) distances between integer points.

/// Returns the Manhattan distance between `a` and `b`, or `None` if their
/// dimensions differ.
pub fn manhattan(a: &[i64], b: &[i64]) -> Option<u64> {
    if a.len() != b.len() {
        return None;
    }
    Some(a.iter().zip(b).map(|(x, y)| x.abs_diff(*y)).sum())
}

/// Returns the Chebyshev distance between `a` and `b`, or `None` if their
/// dimensions differ.
pub fn chebyshev(a: &[i64], b: &[i64]) -> Option<u64> {
    if a.len() != b.len() {
        return None;
    }
    Some(
        a.iter()
            .zip(b)
            .map(|(x, y)| x.abs_diff(*y))
            .max()
            .unwrap_or(0),
    )
}
