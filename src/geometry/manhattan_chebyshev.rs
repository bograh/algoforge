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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plane_distances() {
        assert_eq!(manhattan(&[0, 0], &[3, 4]), Some(7));
        assert_eq!(chebyshev(&[0, 0], &[3, 4]), Some(4));
    }

    #[test]
    fn three_dimensional_distances() {
        let a = [1, 2, 3];
        let b = [4, 0, 3];
        assert_eq!(manhattan(&a, &b), Some(5));
        assert_eq!(chebyshev(&a, &b), Some(3));
    }

    #[test]
    fn negative_coordinates() {
        assert_eq!(manhattan(&[-5], &[5]), Some(10));
        assert_eq!(chebyshev(&[-5, 1], &[5, -1]), Some(10));
    }

    #[test]
    fn mismatched_dimensions_return_none() {
        assert_eq!(manhattan(&[1, 2], &[1]), None);
        assert_eq!(chebyshev(&[1], &[1, 2]), None);
    }

    #[test]
    fn zero_dimensional_points_are_at_distance_zero() {
        assert_eq!(manhattan(&[], &[]), Some(0));
        assert_eq!(chebyshev(&[], &[]), Some(0));
    }
}
