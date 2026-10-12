//! Adjacency list construction from an edge list.

/// Builds an adjacency list with `n` vertices from `(from, to)` edges.
///
/// Returns `None` when an endpoint is out of range.
pub fn build_adjacency_list(
    n: usize,
    edges: &[(usize, usize)],
    directed: bool,
) -> Option<Vec<Vec<usize>>> {
    let mut adj = vec![Vec::new(); n];
    for &(from, to) in edges {
        if from >= n || to >= n {
            return None;
        }
        adj[from].push(to);
        if !directed {
            adj[to].push(from);
        }
    }
    Some(adj)
}

/// Returns the out-degree of every vertex.
pub fn degrees(adj: &[Vec<usize>]) -> Vec<usize> {
    adj.iter().map(Vec::len).collect()
}
