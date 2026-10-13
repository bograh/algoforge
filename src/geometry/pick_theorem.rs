//! Lattice point counts of a simple polygon via Pick's theorem.
//!
//! For a simple polygon whose vertices are lattice points, Pick's theorem states
//! `A = I + B / 2 - 1`, where `A` is the area, `I` the number of interior lattice
//! points and `B` the number of boundary lattice points. Here `2A` comes from the
//! shoelace formula and `B` is the sum of `gcd(|dx|, |dy|)` over the edges, so
//! `I = (2A - B + 2) / 2`. Intermediate products use `i128` to avoid overflow.
//!
//! - Time: O(n log C), where C bounds the coordinate magnitudes
//! - Space: O(1)
//! - Input must be a simple polygon; self-intersecting input may give a
//!   meaningless count (or `None`)

/// Lattice point counts of a polygon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatticeCounts {
    /// Lattice points on the polygon's edges, corners included.
    pub boundary: i64,
    /// Lattice points strictly inside the polygon.
    pub interior: i64,
}

/// Counts the lattice points of the simple polygon `polygon` (vertices in order).
///
/// Returns `None` for fewer than three vertices, zero area, or input that
/// cannot describe a simple lattice polygon, including counts that do not fit
/// in `i64`.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::pick_theorem::{lattice_counts, LatticeCounts};
///
/// let triangle = [(0, 0), (4, 0), (0, 3)];
/// assert_eq!(
///     lattice_counts(&triangle),
///     Some(LatticeCounts { boundary: 8, interior: 3 })
/// );
/// ```
pub fn lattice_counts(polygon: &[(i64, i64)]) -> Option<LatticeCounts> {
    let n = polygon.len();
    if n < 3 {
        return None;
    }
    // Intermediate products of large coordinates overflow i64, so use i128.
    let mut twice_area: i128 = 0;
    let mut boundary: i128 = 0;
    for (i, &(x0, y0)) in polygon.iter().enumerate() {
        let (x1, y1) = polygon[(i + 1) % n];
        let (x0, y0) = (i128::from(x0), i128::from(y0));
        let (x1, y1) = (i128::from(x1), i128::from(y1));
        twice_area += x0 * y1 - x1 * y0;
        boundary += gcd((x1 - x0).abs(), (y1 - y0).abs());
    }
    let area2 = twice_area.abs();
    if area2 == 0 {
        return None;
    }
    // Pick's theorem: 2A = 2I + B - 2, so 2I = 2A - B + 2.
    let interior2 = area2 - boundary + 2;
    if interior2 < 0 || interior2 % 2 != 0 {
        return None;
    }
    Some(LatticeCounts {
        boundary: i64::try_from(boundary).ok()?,
        interior: i64::try_from(interior2 / 2).ok()?,
    })
}

/// Greatest common divisor of two non-negative integers.
fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_square_has_no_interior_points() {
        let square = [(0, 0), (1, 0), (1, 1), (0, 1)];
        assert_eq!(
            lattice_counts(&square),
            Some(LatticeCounts {
                boundary: 4,
                interior: 0,
            })
        );
    }

    #[test]
    fn right_triangle_counts() {
        let triangle = [(0, 0), (4, 0), (0, 3)];
        assert_eq!(
            lattice_counts(&triangle),
            Some(LatticeCounts {
                boundary: 8,
                interior: 3,
            })
        );
    }

    #[test]
    fn square_with_centre_point() {
        let square = [(0, 0), (2, 0), (2, 2), (0, 2)];
        let counts = lattice_counts(&square).unwrap();
        assert_eq!((counts.boundary, counts.interior), (8, 1));
    }

    #[test]
    fn vertex_order_does_not_matter() {
        let clockwise = [(0, 0), (0, 2), (2, 2), (2, 0)];
        let counts = lattice_counts(&clockwise).unwrap();
        assert_eq!((counts.boundary, counts.interior), (8, 1));
    }

    #[test]
    fn degenerate_inputs_return_none() {
        assert_eq!(lattice_counts(&[(0, 0), (1, 1)]), None);
        assert_eq!(lattice_counts(&[(0, 0), (1, 1), (2, 2)]), None);
    }

    #[test]
    fn huge_coordinates_do_not_overflow() {
        // Unit square placed far from the origin: the shoelace terms are
        // about 2^124, which overflows i64 but not i128.
        let big = i64::MAX / 4;
        let square = [
            (big, big),
            (big + 1, big),
            (big + 1, big + 1),
            (big, big + 1),
        ];
        let counts = lattice_counts(&square).unwrap();
        assert_eq!((counts.boundary, counts.interior), (4, 0));
    }
}
