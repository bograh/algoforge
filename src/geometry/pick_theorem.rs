//! Lattice point counts of a simple polygon via Pick's theorem.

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
/// cannot describe a simple lattice polygon.
pub fn lattice_counts(polygon: &[(i64, i64)]) -> Option<LatticeCounts> {
    let n = polygon.len();
    if n < 3 {
        return None;
    }
    let mut twice_area = 0;
    let mut boundary = 0;
    for (i, &(x0, y0)) in polygon.iter().enumerate() {
        let (x1, y1) = polygon[(i + 1) % n];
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
        boundary,
        interior: interior2 / 2,
    })
}

/// Greatest common divisor of two non-negative integers.
fn gcd(mut a: i64, mut b: i64) -> i64 {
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
}
