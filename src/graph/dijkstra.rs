//! Single-source shortest paths with Dijkstra's algorithm.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Distances (`None` when unreachable) and parent pointers for each vertex.
type ShortestTree = (Vec<Option<u64>>, Vec<Option<usize>>);

/// Returns the shortest distance from `source` to every vertex.
///
/// Edges are `(target, weight)` pairs. Unreachable vertices are `None`.
/// Returns `None` if `source` or an edge target is out of range.
pub fn dijkstra(adj: &[Vec<(usize, u64)>], source: usize) -> Option<Vec<Option<u64>>> {
    shortest_tree(adj, source).map(|(dist, _)| dist)
}

/// Distances and parent pointers of the shortest-path tree rooted at `source`.
fn shortest_tree(adj: &[Vec<(usize, u64)>], source: usize) -> Option<ShortestTree> {
    let n = adj.len();
    if source >= n || adj.iter().flatten().any(|&(v, _)| v >= n) {
        return None;
    }
    let mut dist: Vec<Option<u64>> = vec![None; n];
    let mut parent = vec![None; n];
    dist[source] = Some(0);
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0u64, source)));
    while let Some(Reverse((d, u))) = heap.pop() {
        if matches!(dist[u], Some(best) if d > best) {
            continue;
        }
        for &(v, w) in &adj[u] {
            let candidate = d.saturating_add(w);
            match dist[v] {
                Some(current) if current <= candidate => {}
                _ => {
                    dist[v] = Some(candidate);
                    parent[v] = Some(u);
                    heap.push(Reverse((candidate, v)));
                }
            }
        }
    }
    Some((dist, parent))
}
