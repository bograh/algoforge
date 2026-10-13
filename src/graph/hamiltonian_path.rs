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

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks that `path` visits every vertex once and follows edges of `adj`.
    fn is_hamiltonian(adj: &[Vec<usize>], path: &[usize]) -> bool {
        let mut seen = vec![false; adj.len()];
        path.len() == adj.len()
            && path.iter().all(|&v| !std::mem::replace(&mut seen[v], true))
            && path.windows(2).all(|w| adj[w[0]].contains(&w[1]))
    }

    #[test]
    fn path_graph_is_its_own_hamiltonian_path() {
        let adj = vec![vec![1], vec![2], vec![3], vec![]];
        assert_eq!(hamiltonian_path(&adj), Some(vec![0, 1, 2, 3]));
    }

    #[test]
    fn cycle_with_chord_finds_a_valid_path() {
        let adj = vec![vec![1, 2], vec![2], vec![3], vec![0]];
        let path = hamiltonian_path(&adj).expect("exists");
        assert!(is_hamiltonian(&adj, &path));
    }

    #[test]
    fn complete_digraph_has_a_path() {
        let adj: Vec<Vec<usize>> = (0..5)
            .map(|u| (0..5).filter(|&v| v != u).collect())
            .collect();
        let path = hamiltonian_path(&adj).expect("complete");
        assert!(is_hamiltonian(&adj, &path));
    }

    #[test]
    fn star_has_no_hamiltonian_path() {
        // Centre 0 points at leaves that have no outgoing edges.
        let adj = vec![vec![1, 2, 3], vec![], vec![], vec![]];
        assert_eq!(hamiltonian_path(&adj), None);
    }

    #[test]
    fn invalid_neighbour_or_empty_input() {
        assert_eq!(hamiltonian_path(&[vec![4], vec![]]), None);
        assert_eq!(hamiltonian_path(&[]), None);
    }
}
