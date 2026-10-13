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
