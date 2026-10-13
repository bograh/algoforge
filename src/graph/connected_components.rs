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
