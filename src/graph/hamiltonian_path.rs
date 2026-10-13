//! Hamiltonian path.
//!
//! A Hamiltonian path visits each vertex exactly once. Deciding whether one exists
//! is NP-complete, so no polynomial algorithm is known. This module uses depth-first
//! backtracking: extend the current path to an unvisited neighbour, recurse, and undo
//! the step when the branch fails. Every start vertex is tried.
//!
//! The running time is exponential in the number of vertices in the worst case.
//! It is suitable for small graphs, such as puzzle boards or test fixtures, up to a
//! few dozen vertices depending on density.
//!
//! - Time: O(n!) worst case, much less when many branches die early
//! - Space: O(n) for the path and visited set (plus recursion depth n)
/// Returns a directed path that visits every vertex of `adj` exactly once, or `None`
/// if there is none or a neighbour index is out of range.
///
/// # Examples
///
/// ```
/// use algoforge::graph::hamiltonian_path::hamiltonian_path;
///
/// let adj = vec![vec![1], vec![2], vec![3], vec![]];
/// assert_eq!(hamiltonian_path(&adj), Some(vec![0, 1, 2, 3]));
/// ```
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

/// Returns a directed Hamiltonian cycle as a vertex list starting at vertex `0`
/// (the closing edge back to `0` is implied), or `None` if none exists. A single
/// vertex needs a self-loop to close.
///
/// # Examples
///
/// ```
/// use algoforge::graph::hamiltonian_path::hamiltonian_cycle;
///
/// let adj = vec![vec![1], vec![2], vec![0]];
/// assert_eq!(hamiltonian_cycle(&adj), Some(vec![0, 1, 2]));
/// ```
pub fn hamiltonian_cycle(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let n = adj.len();
    if n == 0 || adj.iter().flatten().any(|&v| v >= n) {
        return None;
    }
    let mut visited = vec![false; n];
    let mut path = vec![0];
    visited[0] = true;
    extend_cycle(adj, &mut visited, &mut path).then_some(path)
}

/// Extends `path` to a Hamiltonian cycle through vertex 0.
fn extend_cycle(adj: &[Vec<usize>], visited: &mut [bool], path: &mut Vec<usize>) -> bool {
    let Some(&u) = path.last() else {
        return false;
    };
    if path.len() == adj.len() {
        return adj[u].contains(&0);
    }
    for &v in &adj[u] {
        if !visited[v] {
            visited[v] = true;
            path.push(v);
            if extend_cycle(adj, visited, path) {
                return true;
            }
            path.pop();
            visited[v] = false;
        }
    }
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
    #[test]
    fn cycle_closes_back_to_zero() {
        let adj = vec![vec![1], vec![2], vec![3], vec![0]];
        assert_eq!(hamiltonian_cycle(&adj), Some(vec![0, 1, 2, 3]));
        let path_only = vec![vec![1], vec![2], vec![3], vec![]];
        assert_eq!(hamiltonian_cycle(&path_only), None);
    }
}
