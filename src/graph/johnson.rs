//! All-pairs shortest paths with Johnson's algorithm.

/// Distance matrix where `None` marks an unreachable pair.
pub type Matrix = Vec<Vec<Option<i64>>>;

/// Returns all-pairs shortest distances for a sparse weighted digraph.
///
/// Returns `None` on an out-of-range endpoint or a negative cycle.
pub fn johnson(_n: usize, _edges: &[(usize, usize, i64)]) -> Option<Matrix> {
    todo!()
}
