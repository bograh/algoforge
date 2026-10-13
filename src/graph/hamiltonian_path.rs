//! Hamiltonian path.

/// Returns a directed path that visits every vertex of `adj` exactly once, or `None`
/// if there is none or a neighbour index is out of range.
pub fn hamiltonian_path(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let n = adj.len();
    if n == 0 || adj.iter().flatten().any(|&v| v >= n) {
        return None;
    }
    let mut visited = vec![false; n];
    let mut path = Vec::with_capacity(n);
    (0..n).find_map(|start| {
        path.clear();
        visited.iter_mut().for_each(|v| *v = false);
        extend(adj, &mut visited, &mut path, start).then(|| path.clone())
    })
}

/// Depth-first extension of `path`, which currently ends at `u`.
fn extend(adj: &[Vec<usize>], visited: &mut [bool], path: &mut Vec<usize>, u: usize) -> bool {
    visited[u] = true;
    path.push(u);
    if path.len() == adj.len() {
        return true;
    }
    for &v in &adj[u] {
        if !visited[v] && extend(adj, visited, path, v) {
            return true;
        }
    }
    visited[u] = false;
    path.pop();
    false
}
