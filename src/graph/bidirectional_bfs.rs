//! Bidirectional breadth-first search for unweighted shortest paths.

/// Finds a shortest path (fewest edges) from `source` to `target` in a directed
/// graph given as adjacency lists.
///
/// Returns the vertices of the path in order, starting with `source` and ending
/// with `target`, or `None` if `target` is unreachable or an index is out of range.
pub fn bidirectional_bfs(
    _adj: &[Vec<usize>],
    _source: usize,
    _target: usize,
) -> Option<Vec<usize>> {
    todo!()
}
