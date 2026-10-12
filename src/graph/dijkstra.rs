//! Single-source shortest paths with Dijkstra's algorithm.
//!
//! Grows the set of vertices with settled distances from the source, always
//! expanding the closest unsettled vertex. A binary heap holds candidate
//! distances and stale entries are skipped when popped. Correct only for
//! non-negative weights; use Bellman-Ford when negative edges exist.
//!
//! - Time: O((V + E) log V) with a binary heap
//! - Space: O(V + E)

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Distances (`None` when unreachable) and parent pointers for each vertex.
type ShortestTree = (Vec<Option<u64>>, Vec<Option<usize>>);

/// Returns the shortest distance from `source` to every vertex.
///
/// Edges are `(target, weight)` pairs. Unreachable vertices are `None`.
/// Returns `None` if `source` or an edge target is out of range.
///
/// # Examples
///
/// ```
/// use algoforge::graph::dijkstra::dijkstra;
///
/// let adj = vec![vec![(1, 4), (2, 1)], vec![(3, 1)], vec![(1, 2)], vec![]];
/// let dist = dijkstra(&adj, 0).unwrap();
/// assert_eq!(dist, vec![Some(0), Some(3), Some(1), Some(4)]);
/// ```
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

/// Returns the shortest distance and one shortest path from `source` to `target`.
///
/// The path includes both endpoints. Returns `None` if the target is
/// unreachable or any index is out of range.
///
/// # Examples
///
/// ```
/// use algoforge::graph::dijkstra::shortest_path_to;
///
/// let adj = vec![vec![(1, 4), (2, 1)], vec![(3, 1)], vec![(1, 2)], vec![]];
/// assert_eq!(shortest_path_to(&adj, 0, 3), Some((4, vec![0, 2, 1, 3])));
/// ```
pub fn shortest_path_to(
    adj: &[Vec<(usize, u64)>],
    source: usize,
    target: usize,
) -> Option<(u64, Vec<usize>)> {
    let (dist, parent) = shortest_tree(adj, source)?;
    let total = dist.get(target).copied().flatten()?;
    let mut path = vec![target];
    let mut cur = target;
    while let Some(p) = parent[cur] {
        path.push(p);
        cur = p;
    }
    path.reverse();
    Some((total, path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Vec<(usize, u64)>> {
        // 0 -> 1 (4), 0 -> 2 (1), 2 -> 1 (2), 1 -> 3 (5), 2 -> 3 (8); 4 is isolated.
        vec![
            vec![(1, 4), (2, 1)],
            vec![(3, 5)],
            vec![(1, 2), (3, 8)],
            vec![],
            vec![],
        ]
    }

    #[test]
    fn finds_cheapest_distances() {
        let dist = dijkstra(&sample(), 0).unwrap();
        assert_eq!(dist, vec![Some(0), Some(3), Some(1), Some(8), None]);
    }

    #[test]
    fn prefers_more_hops_when_cheaper() {
        let adj = vec![vec![(1, 10), (2, 1)], vec![(3, 1)], vec![(1, 1)], vec![]];
        assert_eq!(dijkstra(&adj, 0).unwrap()[1], Some(2));
    }

    #[test]
    fn zero_weight_edges_are_allowed() {
        let adj = vec![vec![(1, 0)], vec![(2, 0)], vec![]];
        assert_eq!(dijkstra(&adj, 0).unwrap(), vec![Some(0), Some(0), Some(0)]);
    }

    #[test]
    fn invalid_input_returns_none() {
        assert_eq!(dijkstra(&sample(), 9), None);
        assert_eq!(dijkstra(&[vec![(4, 1)]], 0), None);
    }

    #[test]
    fn single_vertex() {
        assert_eq!(dijkstra(&[vec![]], 0), Some(vec![Some(0)]));
    }

    #[test]
    fn shortest_path_reconstructs_route() {
        let adj = sample();
        assert_eq!(shortest_path_to(&adj, 0, 3), Some((8, vec![0, 2, 1, 3])));
        assert_eq!(shortest_path_to(&adj, 0, 0), Some((0, vec![0])));
    }

    #[test]
    fn shortest_path_rejects_unreachable_targets() {
        assert_eq!(shortest_path_to(&sample(), 0, 4), None);
        assert_eq!(shortest_path_to(&sample(), 0, 40), None);
    }
}
