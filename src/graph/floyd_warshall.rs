//! All-pairs shortest paths with the Floyd-Warshall algorithm.

/// Returns the all-pairs distance matrix for a weighted directed edge list.
///
/// `result[i][j]` is the shortest distance from `i` to `j`, or `None` when
/// `j` is unreachable. Returns `None` on an out-of-range endpoint or a
/// negative cycle.
pub fn floyd_warshall(_n: usize, _edges: &[(usize, usize, i64)]) -> Option<Vec<Vec<Option<i64>>>> {
    todo!()
}
