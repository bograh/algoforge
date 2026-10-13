//! Bipartite checking by two-colouring.
//!
//! A graph is bipartite exactly when its vertices can be split into two sides
//! with every edge crossing between them. A BFS colours each unvisited
//! component starting with `false`, giving each neighbour the opposite colour.
//! A neighbour that already has the same colour is an odd cycle, so the graph
//! is not bipartite. Equivalently, a graph is bipartite if and only if it
//! contains no odd cycle.
//!
//! - Time: O(V + E)
//! - Space: O(V)

use std::collections::VecDeque;

/// Returns a two-colouring of an undirected graph, or `None` if the graph is
/// not bipartite.
///
/// `adj` must be symmetric. Each colour is `false` or `true`, and each edge
/// joins vertices of different colours. Returns `None` for out-of-range
/// neighbours too.
///
/// # Examples
///
/// ```
/// use algoforge::graph::bipartite_check::two_colour;
///
/// let square = vec![vec![1, 3], vec![0, 2], vec![1, 3], vec![0, 2]];
/// let colour = two_colour(&square).unwrap();
/// assert_ne!(colour[0], colour[1]);
/// assert_eq!(two_colour(&[vec![1, 2], vec![0, 2], vec![0, 1]]), None);
/// ```
pub fn two_colour(adj: &[Vec<usize>]) -> Option<Vec<bool>> {
    let n = adj.len();
    if adj.iter().flatten().any(|&v| v >= n) {
        return None;
    }
    let mut colour: Vec<Option<bool>> = vec![None; n];
    let mut queue = VecDeque::new();
    for start in 0..n {
        if colour[start].is_some() {
            continue;
        }
        colour[start] = Some(false);
        queue.push_back(start);
        while let Some(u) = queue.pop_front() {
            let next = !colour[u]?;
            for &v in &adj[u] {
                match colour[v] {
                    None => {
                        colour[v] = Some(next);
                        queue.push_back(v);
                    }
                    Some(c) if c == next => {}
                    Some(_) => return None,
                }
            }
        }
    }
    colour.into_iter().collect()
}

/// Returns the two vertex sides `(left, right)` of a bipartite graph.
///
/// Each side is in increasing order. Returns `None` if the graph is not
/// bipartite or contains an out-of-range neighbour.
///
/// # Examples
///
/// ```
/// use algoforge::graph::bipartite_check::bipartition;
///
/// let path = vec![vec![1], vec![0, 2], vec![1]];
/// assert_eq!(bipartition(&path), Some((vec![0, 2], vec![1])));
/// ```
pub fn bipartition(adj: &[Vec<usize>]) -> Option<(Vec<usize>, Vec<usize>)> {
    let colour = two_colour(adj)?;
    let left = (0..colour.len()).filter(|&v| !colour[v]).collect();
    let right = (0..colour.len()).filter(|&v| colour[v]).collect();
    Some((left, right))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn undirected(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
        let mut adj = vec![Vec::new(); n];
        for &(u, v) in edges {
            adj[u].push(v);
            adj[v].push(u);
        }
        adj
    }

    fn assert_proper(adj: &[Vec<usize>], colour: &[bool]) {
        for (u, vs) in adj.iter().enumerate() {
            for &v in vs {
                assert_ne!(colour[u], colour[v]);
            }
        }
    }

    #[test]
    fn even_cycle_is_bipartite() {
        let adj = undirected(4, &[(0, 1), (1, 2), (2, 3), (3, 0)]);
        let colour = two_colour(&adj).unwrap();
        assert_proper(&adj, &colour);
    }

    #[test]
    fn odd_cycle_is_not_bipartite() {
        let adj = undirected(3, &[(0, 1), (1, 2), (2, 0)]);
        assert_eq!(two_colour(&adj), None);
    }

    #[test]
    fn disconnected_components_are_coloured_independently() {
        let adj = undirected(5, &[(0, 1), (2, 3), (3, 4)]);
        let colour = two_colour(&adj).unwrap();
        assert_proper(&adj, &colour);
    }

    #[test]
    fn self_loop_is_not_bipartite() {
        assert_eq!(two_colour(&[vec![0]]), None);
    }

    #[test]
    fn empty_and_invalid_inputs() {
        assert_eq!(two_colour(&[]), Some(vec![]));
        assert_eq!(two_colour(&[vec![4], vec![]]), None);
    }

    #[test]
    fn bipartition_splits_a_path_alternately() {
        let adj = undirected(4, &[(0, 1), (1, 2), (2, 3)]);
        assert_eq!(bipartition(&adj), Some((vec![0, 2], vec![1, 3])));
    }

    #[test]
    fn bipartition_fails_on_triangles() {
        let adj = undirected(3, &[(0, 1), (1, 2), (2, 0)]);
        assert_eq!(bipartition(&adj), None);
    }
}
