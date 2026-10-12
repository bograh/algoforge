//! Single-source shortest paths with Bellman-Ford.

/// Returns shortest distances from `source` over a weighted edge list.
///
/// Edges are `(from, to, weight)` and may be negative. Returns `None` if
/// `source` or an edge endpoint is out of range, or if a negative cycle is
/// reachable from `source`.
pub fn bellman_ford(
    _n: usize,
    _edges: &[(usize, usize, i64)],
    _source: usize,
) -> Option<Vec<Option<i64>>> {
    todo!()
}
