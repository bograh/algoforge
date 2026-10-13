//! Connected components of an undirected graph.

use std::collections::VecDeque;

/// Returns a component label for every vertex.
///
/// Labels are `0, 1, 2, ...` in order of each component's smallest vertex.
/// `adj` must be symmetric. Returns `None` for out-of-range neighbours.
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
}
