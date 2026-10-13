//! Bidirectional breadth-first search for unweighted shortest paths.

use std::cmp::Ordering;

/// Finds a shortest path (fewest edges) from `source` to `target` in a directed
/// graph given as adjacency lists.
///
/// Returns the vertices of the path in order, starting with `source` and ending
/// with `target`, or `None` if `target` is unreachable or an index is out of range.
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
