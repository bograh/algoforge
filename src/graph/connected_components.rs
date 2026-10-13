//! Connected components of an undirected graph.
//!
//! Each unlabelled vertex starts a breadth-first search that labels everything
//! it can reach with a fresh component id. Two vertices share a label exactly
//! when a path connects them. The input must be symmetric, so that an edge
//! seen from one side is also seen from the other.
//!
//! - Time: O(V + E)
//! - Space: O(V)

use std::collections::VecDeque;

/// Returns a component label for every vertex.
///
/// Labels are `0, 1, 2, ...` in order of each component's smallest vertex.
/// `adj` must be symmetric. Returns `None` for out-of-range neighbours.
///
/// # Examples
///
/// ```
/// use algoforge::graph::connected_components::connected_components;
///
/// let adj = vec![vec![1], vec![0], vec![3], vec![2], vec![]];
/// assert_eq!(connected_components(&adj), Some(vec![0, 0, 1, 1, 2]));
/// ```
pub fn connected_components(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let n = adj.len();
    if adj.iter().flatten().any(|&v| v >= n) {
        return None;
    }
    const UNLABELLED: usize = usize::MAX;
    let mut label = vec![UNLABELLED; n];
    let mut next_label = 0;
    let mut queue = VecDeque::new();
    for start in 0..n {
        if label[start] != UNLABELLED {
            continue;
        }
        label[start] = next_label;
        queue.push_back(start);
        while let Some(u) = queue.pop_front() {
            for &v in &adj[u] {
                if label[v] == UNLABELLED {
                    label[v] = next_label;
                    queue.push_back(v);
                }
            }
        }
        next_label += 1;
    }
    Some(label)
}

/// Returns the number of vertices in each component, indexed by label.
///
/// Returns `None` for out-of-range neighbours.
///
/// # Examples
///
/// ```
/// use algoforge::graph::connected_components::component_sizes;
///
/// let adj = vec![vec![1], vec![0], vec![]];
/// assert_eq!(component_sizes(&adj), Some(vec![2, 1]));
/// ```
pub fn component_sizes(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let label = connected_components(adj)?;
    let count = label.iter().map(|&c| c + 1).max().unwrap_or(0);
    let mut sizes = vec![0; count];
    for &c in &label {
        sizes[c] += 1;
    }
    Some(sizes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_two_components() {
        let adj = vec![vec![1], vec![0], vec![3], vec![2]];
        assert_eq!(connected_components(&adj), Some(vec![0, 0, 1, 1]));
    }

    #[test]
    fn isolated_vertices_get_their_own_labels() {
        let adj = vec![vec![], vec![], vec![]];
        assert_eq!(connected_components(&adj), Some(vec![0, 1, 2]));
    }

    #[test]
    fn one_big_component() {
        let adj = vec![vec![1, 2], vec![0], vec![0, 3], vec![2]];
        assert_eq!(connected_components(&adj), Some(vec![0, 0, 0, 0]));
    }

    #[test]
    fn labels_follow_smallest_vertex_order() {
        let adj = vec![vec![2], vec![], vec![0]];
        assert_eq!(connected_components(&adj), Some(vec![0, 1, 0]));
    }

    #[test]
    fn empty_graph_and_invalid_neighbour() {
        assert_eq!(connected_components(&[]), Some(vec![]));
        assert_eq!(connected_components(&[vec![9]]), None);
    }

    #[test]
    fn sizes_match_labels() {
        let adj = vec![vec![1], vec![0], vec![3], vec![2], vec![]];
        assert_eq!(component_sizes(&adj), Some(vec![2, 2, 1]));
    }

    #[test]
    fn sizes_of_empty_graph_are_empty() {
        assert_eq!(component_sizes(&[]), Some(vec![]));
    }
}
