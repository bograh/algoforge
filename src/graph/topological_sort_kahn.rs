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

#[cfg(test)]
mod tests {
    use super::*;

    fn is_valid_order(adj: &[Vec<usize>], order: &[usize]) -> bool {
        let mut pos = vec![0; adj.len()];
        for (i, &v) in order.iter().enumerate() {
            pos[v] = i;
        }
        order.len() == adj.len()
            && adj
                .iter()
                .enumerate()
                .all(|(u, vs)| vs.iter().all(|&v| pos[u] < pos[v]))
    }

    #[test]
    fn orders_a_dag() {
        let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
        let order = topological_sort(&adj).unwrap();
        assert!(is_valid_order(&adj, &order));
    }

    #[test]
    fn detects_cycles() {
        let adj = vec![vec![1], vec![2], vec![0]];
        assert_eq!(topological_sort(&adj), None);
    }

    #[test]
    fn self_loop_is_a_cycle() {
        assert_eq!(topological_sort(&[vec![0]]), None);
    }

    #[test]
    fn empty_and_edgeless_graphs() {
        assert_eq!(topological_sort(&[]), Some(vec![]));
        assert_eq!(topological_sort(&[vec![], vec![]]), Some(vec![0, 1]));
    }

    #[test]
    fn out_of_range_edge_is_rejected() {
        assert_eq!(topological_sort(&[vec![3], vec![]]), None);
    }
}
