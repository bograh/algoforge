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
pub fn lattice_counts(_polygon: &[(i64, i64)]) -> Option<LatticeCounts> {
    todo!()
}
