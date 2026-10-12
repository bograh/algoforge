//! Adjacency list construction from an edge list.
//!
//! Graphs are stored as `Vec<Vec<usize>>`, where `adj[u]` lists the neighbours
//! of vertex `u`. Undirected graphs store each edge in both directions. The
//! builder checks endpoints and returns `None` instead of panicking.
//!
//! - Build time: O(V + E)
//! - Transpose time: O(V + E)
//! - Space: O(V + E)

/// Builds an adjacency list with `n` vertices from `(from, to)` edges.
///
/// Returns `None` when an endpoint is out of range.
///
/// # Examples
///
/// ```
/// use algoforge::graph::adjacency_list::build_adjacency_list;
///
/// let adj = build_adjacency_list(3, &[(0, 1), (1, 2)], false).unwrap();
/// assert_eq!(adj, vec![vec![1], vec![0, 2], vec![1]]);
/// assert!(build_adjacency_list(2, &[(0, 2)], true).is_none());
/// ```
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

/// Returns the reversed graph, where every edge `u -> v` becomes `v -> u`.
///
/// # Examples
///
/// ```
/// use algoforge::graph::adjacency_list::transpose;
///
/// let adj = vec![vec![1, 2], vec![2], vec![]];
/// assert_eq!(transpose(&adj), vec![vec![], vec![0], vec![0, 1]]);
/// ```
pub fn transpose(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut rev = vec![Vec::new(); adj.len()];
    for (u, targets) in adj.iter().enumerate() {
        for &v in targets {
            rev[v].push(u);
        }
    }
    rev
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directed_edges_go_one_way() {
        let adj = build_adjacency_list(3, &[(0, 1), (1, 2)], true).unwrap();
        assert_eq!(adj, vec![vec![1], vec![2], vec![]]);
    }

    #[test]
    fn undirected_edges_are_mirrored() {
        let adj = build_adjacency_list(3, &[(0, 1), (1, 2)], false).unwrap();
        assert_eq!(adj, vec![vec![1], vec![0, 2], vec![1]]);
    }

    #[test]
    fn out_of_range_endpoint_is_rejected() {
        assert!(build_adjacency_list(2, &[(0, 2)], true).is_none());
        assert!(build_adjacency_list(2, &[(5, 0)], false).is_none());
    }

    #[test]
    fn empty_graph_and_degrees() {
        let adj = build_adjacency_list(0, &[], true).unwrap();
        assert!(adj.is_empty());
        let adj = build_adjacency_list(4, &[(0, 1), (0, 2), (2, 3)], true).unwrap();
        assert_eq!(degrees(&adj), vec![2, 0, 1, 0]);
    }

    #[test]
    fn parallel_edges_are_kept() {
        let adj = build_adjacency_list(2, &[(0, 1), (0, 1)], true).unwrap();
        assert_eq!(adj[0], vec![1, 1]);
    }

    #[test]
    fn transpose_reverses_edges() {
        let adj = build_adjacency_list(3, &[(0, 1), (0, 2), (2, 1)], true).unwrap();
        let rev = transpose(&adj);
        assert_eq!(rev, vec![vec![], vec![0, 2], vec![0]]);
    }

    #[test]
    fn transpose_of_transpose_is_original() {
        let adj = build_adjacency_list(4, &[(0, 3), (1, 2), (3, 1)], true).unwrap();
        assert_eq!(transpose(&transpose(&adj)), adj);
    }
}
