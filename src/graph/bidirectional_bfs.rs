//! Bidirectional breadth-first search for unweighted shortest paths.
//!
//! Two breadth-first searches run at once. One starts at `source` and follows
//! edges forward. The other starts at `target` and follows edges backwards.
//! Each step expands the side with the smaller frontier, one whole level at a
//! time. When a vertex is reached by both searches, the route through it is a
//! candidate. Expansion stops after the level that produced a candidate, and the
//! shortest candidate is returned.
//!
//! Because each side only explores about half the distance, the number of
//! vertices visited is often far smaller than a single BFS from `source`.
//!
//! - Time: O(n + m) worst case, usually much less than a full BFS
//! - Space: O(n + m) for the reverse adjacency lists and both search trees

use std::cmp::Ordering;

/// Finds a shortest path (fewest edges) from `source` to `target` in a directed
/// graph given as adjacency lists.
///
/// Returns the vertices of the path in order, starting with `source` and ending
/// with `target`, or `None` if `target` is unreachable or an index is out of range.
///
/// # Examples
///
/// ```
/// use algoforge::graph::bidirectional_bfs::bidirectional_bfs;
///
/// // 0 -> 1 -> 2 -> 3 and a shortcut 0 -> 3.
/// let adj = vec![vec![1, 3], vec![2], vec![3], vec![]];
/// assert_eq!(bidirectional_bfs(&adj, 0, 3), Some(vec![0, 3]));
/// assert_eq!(bidirectional_bfs(&adj, 3, 0), None);
/// ```
pub fn bidirectional_bfs(adj: &[Vec<usize>], source: usize, target: usize) -> Option<Vec<usize>> {
    let n = adj.len();
    if source >= n || target >= n || adj.iter().flatten().any(|&v| v >= n) {
        return None;
    }
    if source == target {
        return Some(vec![source]);
    }

    // The backward search follows edges in reverse.
    let mut reverse = vec![Vec::new(); n];
    for (u, nbrs) in adj.iter().enumerate() {
        for &v in nbrs {
            reverse[v].push(u);
        }
    }

    let mut fwd = Search::new(n, source);
    let mut bwd = Search::new(n, target);
    // Best meeting point so far: (total edges, vertex where the searches meet).
    let mut best: Option<(usize, usize)> = None;
    while best.is_none() && !fwd.frontier.is_empty() && !bwd.frontier.is_empty() {
        // Grow whichever side has the smaller frontier.
        if fwd.frontier.len() <= bwd.frontier.len() {
            fwd.expand(adj, &bwd, &mut best);
        } else {
            bwd.expand(&reverse, &fwd, &mut best);
        }
    }

    let (_, meet) = best?;
    let mut path = vec![meet];
    let mut v = meet;
    while v != source {
        v = fwd.parent[v];
        path.push(v);
    }
    path.reverse();
    let mut v = meet;
    while v != target {
        v = bwd.parent[v];
        path.push(v);
    }
    Some(path)
}

/// Number of edges on a shortest path from `source` to `target`, or `None` if
/// there is none.
///
/// # Examples
///
/// ```
/// use algoforge::graph::bidirectional_bfs::bidirectional_distance;
///
/// let adj = vec![vec![1], vec![2], vec![]];
/// assert_eq!(bidirectional_distance(&adj, 0, 2), Some(2));
/// ```
pub fn bidirectional_distance(adj: &[Vec<usize>], source: usize, target: usize) -> Option<usize> {
    bidirectional_bfs(adj, source, target).map(|path| path.len() - 1)
}

/// One side of the search: distances, parents and the current level.
struct Search {
    dist: Vec<usize>,
    parent: Vec<usize>,
    frontier: Vec<usize>,
}

impl Search {
    fn new(n: usize, start: usize) -> Self {
        let mut dist = vec![usize::MAX; n];
        dist[start] = 0;
        Search {
            dist,
            parent: vec![usize::MAX; n],
            frontier: vec![start],
        }
    }

    /// Expands the whole current level along `graph`, recording any vertex that
    /// the other search has already reached.
    fn expand(&mut self, graph: &[Vec<usize>], other: &Search, best: &mut Option<(usize, usize)>) {
        let mut next = Vec::new();
        for &u in &self.frontier {
            for &v in &graph[u] {
                if self.dist[v] != usize::MAX {
                    continue;
                }
                self.dist[v] = self.dist[u] + 1;
                self.parent[v] = u;
                next.push(v);
                if other.dist[v] != usize::MAX {
                    let total = self.dist[v] + other.dist[v];
                    let better = match best {
                        None => true,
                        Some((t, _)) => total.cmp(t) == Ordering::Less,
                    };
                    if better {
                        *best = Some((total, v));
                    }
                }
            }
        }
        self.frontier = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plain BFS distance in edges, used as the reference.
    fn bfs_distance(adj: &[Vec<usize>], source: usize, target: usize) -> Option<usize> {
        let mut dist = vec![usize::MAX; adj.len()];
        dist[source] = 0;
        let mut queue = std::collections::VecDeque::from([source]);
        while let Some(u) = queue.pop_front() {
            for &v in &adj[u] {
                if dist[v] == usize::MAX {
                    dist[v] = dist[u] + 1;
                    queue.push_back(v);
                }
            }
        }
        (dist[target] != usize::MAX).then_some(dist[target])
    }

    fn assert_valid_path(adj: &[Vec<usize>], path: &[usize], source: usize, target: usize) {
        assert_eq!(path.first(), Some(&source));
        assert_eq!(path.last(), Some(&target));
        for pair in path.windows(2) {
            assert!(adj[pair[0]].contains(&pair[1]), "{pair:?} is not an edge");
        }
    }

    #[test]
    fn path_on_a_line() {
        let adj = vec![vec![1], vec![2], vec![3], vec![]];
        assert_eq!(bidirectional_bfs(&adj, 0, 3), Some(vec![0, 1, 2, 3]));
        assert_eq!(bidirectional_bfs(&adj, 1, 1), Some(vec![1]));
    }

    #[test]
    fn respects_edge_direction() {
        let adj = vec![vec![1], vec![]];
        assert_eq!(bidirectional_bfs(&adj, 0, 1), Some(vec![0, 1]));
        assert_eq!(bidirectional_bfs(&adj, 1, 0), None);
    }

    #[test]
    fn takes_the_shorter_of_two_routes() {
        // 0 -> 1 -> 2 -> 5 is longer than 0 -> 3 -> 5.
        let adj = vec![vec![1, 3], vec![2], vec![5], vec![5], vec![], vec![]];
        assert_eq!(bidirectional_bfs(&adj, 0, 5), Some(vec![0, 3, 5]));
    }

    #[test]
    fn rejects_out_of_range_indices() {
        let adj = vec![vec![1], vec![]];
        assert_eq!(bidirectional_bfs(&adj, 0, 2), None);
        assert_eq!(bidirectional_bfs(&[vec![4]], 0, 0), None);
    }

    #[test]
    fn matches_bfs_distance_on_pseudo_random_graphs() {
        // Fixed-seed LCG keeps the graphs deterministic.
        let mut state: u64 = 0x7ad3_1f0c_55e2_9b41;
        let mut next = move |bound: u64| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) % bound
        };
        for n in 2..=15usize {
            let mut adj = vec![Vec::new(); n];
            for (u, nbrs) in adj.iter_mut().enumerate() {
                for v in 0..n {
                    if u != v && next(4) == 0 {
                        nbrs.push(v);
                    }
                }
            }
            for source in 0..n {
                for target in 0..n {
                    let expected = bfs_distance(&adj, source, target);
                    match bidirectional_bfs(&adj, source, target) {
                        Some(path) => {
                            assert_eq!(Some(path.len() - 1), expected, "n={n} {source}->{target}");
                            assert_valid_path(&adj, &path, source, target);
                        }
                        None => assert_eq!(expected, None, "n={n} {source}->{target}"),
                    }
                }
            }
        }
    }

    #[test]
    fn distance_helper_counts_edges() {
        let adj = vec![vec![1], vec![2], vec![3], vec![]];
        assert_eq!(bidirectional_distance(&adj, 0, 3), Some(3));
        assert_eq!(bidirectional_distance(&adj, 3, 0), None);
    }
}
