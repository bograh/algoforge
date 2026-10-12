//! Topological sort with Kahn's algorithm.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::VecDeque;

/// Returns a topological order, or `None` if the graph has a cycle.
///
/// Also returns `None` if an edge points outside the graph.
pub fn topological_sort(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let n = adj.len();
    let mut indegree = vec![0usize; n];
    for &v in adj.iter().flatten() {
        *indegree.get_mut(v)? += 1;
    }
    let mut ready: VecDeque<usize> = (0..n).filter(|&v| indegree[v] == 0).collect();
    let mut order = Vec::with_capacity(n);
    while let Some(u) = ready.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            indegree[v] -= 1;
            if indegree[v] == 0 {
                ready.push_back(v);
            }
        }
    }
    (order.len() == n).then_some(order)
}
