//! Adjacency list construction from an edge list.

/// Builds an adjacency list with `n` vertices from `(from, to)` edges.
///
/// Returns `None` when an endpoint is out of range.
pub fn build_adjacency_list(
    _n: usize,
    _edges: &[(usize, usize)],
    _directed: bool,
) -> Option<Vec<Vec<usize>>> {
    todo!()
}

/// Returns the out-degree of every vertex.
pub fn degrees(_adj: &[Vec<usize>]) -> Vec<usize> {
    todo!()
}
