//! Breadth-first search.

use std::collections::VecDeque;

/// Returns the BFS visiting order starting from `source`.
///
/// Vertices unreachable from `source` are omitted. An out-of-range source
/// yields an empty order.
pub fn bfs_order(adj: &[Vec<usize>], source: usize) -> Vec<usize> {
    if source >= adj.len() {
        return Vec::new();
    }
    let mut seen = vec![false; adj.len()];
    let mut order = Vec::new();
    let mut queue = VecDeque::new();
    seen[source] = true;
    queue.push_back(source);
    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            if !seen[v] {
                seen[v] = true;
                queue.push_back(v);
            }
        }
    }
    order
}

/// Returns the number of edges on a shortest path from `source` to each vertex.
///
/// Unreachable vertices are `None`.
pub fn bfs_distances(adj: &[Vec<usize>], source: usize) -> Vec<Option<usize>> {
    let mut dist = vec![None; adj.len()];
    if source >= adj.len() {
        return dist;
    }
    dist[source] = Some(0);
    let mut queue = VecDeque::from([source]);
    while let Some(u) = queue.pop_front() {
        let Some(du) = dist[u] else { continue };
        for &v in &adj[u] {
            if dist[v].is_none() {
                dist[v] = Some(du + 1);
                queue.push_back(v);
            }
        }
    }
    dist
}
