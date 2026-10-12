//! Topological sorting with Kahn's algorithm.
//!
//! Repeatedly removes vertices with no incoming edges, tracking in-degrees as
//! edges are consumed. If every vertex is removed the graph is a DAG and the
//! removal order is a valid topological order. If some vertices remain, they
//! all lie on or behind a cycle and no order exists.
//!
//! - Time: O(V + E)
//! - Space: O(V)

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::VecDeque;

/// Returns a topological order, or `None` if the graph has a cycle.
///
/// Also returns `None` if an edge points outside the graph.
///
/// # Examples
///
/// ```
/// use algoforge::graph::topological_sort_kahn::topological_sort;
///
/// let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
/// assert_eq!(topological_sort(&adj), Some(vec![0, 1, 2, 3]));
/// assert_eq!(topological_sort(&[vec![1], vec![0]]), None);
/// ```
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

/// Like [`topological_sort`], but always picks the smallest available vertex.
///
/// The result is the lexicographically smallest valid order, which makes
/// output deterministic and easy to compare in tests.
///
/// # Examples
///
/// ```
/// use algoforge::graph::topological_sort_kahn::topological_sort_smallest_first;
///
/// let adj = vec![vec![2], vec![2], vec![]];
/// assert_eq!(topological_sort_smallest_first(&adj), Some(vec![0, 1, 2]));
/// ```
pub fn topological_sort_smallest_first(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let n = adj.len();
    let mut indegree = vec![0usize; n];
    for &v in adj.iter().flatten() {
        *indegree.get_mut(v)? += 1;
    }
    let mut ready: BinaryHeap<Reverse<usize>> =
        (0..n).filter(|&v| indegree[v] == 0).map(Reverse).collect();
    let mut order = Vec::with_capacity(n);
    while let Some(Reverse(u)) = ready.pop() {
        order.push(u);
        for &v in &adj[u] {
            indegree[v] -= 1;
            if indegree[v] == 0 {
                ready.push(Reverse(v));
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

    #[test]
    fn smallest_first_is_lexicographically_least() {
        // Both 0 and 1 are free at the start, and 0 is picked first.
        let adj = vec![vec![2], vec![2], vec![]];
        assert_eq!(topological_sort_smallest_first(&adj), Some(vec![0, 1, 2]));
        // Only 2 is free at the start, so it must come first.
        let adj = vec![vec![], vec![], vec![0, 1]];
        assert_eq!(topological_sort_smallest_first(&adj), Some(vec![2, 0, 1]));
    }

    #[test]
    fn smallest_first_detects_cycles() {
        assert_eq!(topological_sort_smallest_first(&[vec![1], vec![0]]), None);
    }
}
