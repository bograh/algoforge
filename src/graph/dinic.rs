//! Dinic's maximum flow.
//!
//! Dinic's algorithm repeats two steps until the sink is unreachable. A BFS builds
//! a level graph from the source over residual edges. A DFS then sends blocking
//! flow along level-increasing edges, using a per-vertex pointer so each edge is
//! abandoned once it is useless. Each phase lengthens the shortest augmenting path.
//!
//! Capacities are `i64`; reverse edges start with capacity zero and grow as flow
//! is pushed, which is how augmenting paths can undo earlier decisions.
//!
//! - Time: O(V^2 E) in general, O(E sqrt V) for unit-capacity networks
//! - Space: O(V + E)
use std::collections::VecDeque;

/// A directed flow network with integer capacities.
#[derive(Debug, Clone)]
///
/// # Examples
///
/// ```
/// use algoforge::graph::dinic::Dinic;
///
/// let mut g = Dinic::new(4);
/// g.add_edge(0, 1, 3);
/// g.add_edge(0, 2, 2);
/// g.add_edge(1, 3, 2);
/// g.add_edge(2, 3, 3);
/// assert_eq!(g.max_flow(0, 3), 4);
/// ```
pub struct Dinic {
    /// Indices into `edges` of the edges leaving each vertex.
    adj: Vec<Vec<usize>>,
    /// Edges stored in pairs: edge `e` and its reverse `e ^ 1`.
    edges: Vec<Edge>,
    level: Vec<i32>,
    next: Vec<usize>,
}

#[derive(Debug, Clone, Copy)]
struct Edge {
    to: usize,
    cap: i64,
}

impl Dinic {
    /// Creates a network with `n` vertices numbered `0..n` and no edges.
    pub fn new(n: usize) -> Self {
        Self {
            adj: vec![Vec::new(); n],
            edges: Vec::new(),
            level: vec![-1; n],
            next: vec![0; n],
        }
    }

    /// Adds a directed edge `u -> v` with capacity `cap`, which should be non-negative.
    pub fn add_edge(&mut self, u: usize, v: usize, cap: i64) {
        self.adj[u].push(self.edges.len());
        self.edges.push(Edge { to: v, cap });
        self.adj[v].push(self.edges.len());
        self.edges.push(Edge { to: u, cap: 0 });
    }

    /// Returns the maximum flow from `s` to `t`. Residual capacities are kept, so a
    /// later call returns only the additional flow that became possible.
    pub fn max_flow(&mut self, s: usize, t: usize) -> i64 {
        if s == t {
            return 0;
        }
        let mut flow = 0;
        while self.bfs(s, t) {
            self.next.iter_mut().for_each(|x| *x = 0);
            loop {
                let pushed = self.dfs(s, t, i64::MAX);
                if pushed == 0 {
                    break;
                }
                flow += pushed;
            }
        }
        flow
    }

    /// Builds the level graph; returns whether `t` is reachable from `s`.
    fn bfs(&mut self, s: usize, t: usize) -> bool {
        self.level.iter_mut().for_each(|l| *l = -1);
        self.level[s] = 0;
        let mut queue = VecDeque::from([s]);
        while let Some(u) = queue.pop_front() {
            for &e in &self.adj[u] {
                let Edge { to, cap } = self.edges[e];
                if cap > 0 && self.level[to] < 0 {
                    self.level[to] = self.level[u] + 1;
                    queue.push_back(to);
                }
            }
        }
        self.level[t] >= 0
    }

    /// Sends up to `limit` units from `u` to `t` along level-increasing edges.
    fn dfs(&mut self, u: usize, t: usize, limit: i64) -> i64 {
        if u == t {
            return limit;
        }
        while self.next[u] < self.adj[u].len() {
            let e = self.adj[u][self.next[u]];
            let Edge { to, cap } = self.edges[e];
            if cap > 0 && self.level[to] == self.level[u] + 1 {
                let pushed = self.dfs(to, t, limit.min(cap));
                if pushed > 0 {
                    self.edges[e].cap -= pushed;
                    self.edges[e ^ 1].cap += pushed;
                    return pushed;
                }
            }
            self.next[u] += 1;
        }
        0
    }
}

/// Returns, for each vertex, whether it is reachable from `s` in the residual
/// network. Call after `max_flow`: the edges from reachable to unreachable vertices
/// then form a minimum cut.
///
/// # Examples
///
/// ```
/// use algoforge::graph::dinic::{min_cut_side, Dinic};
///
/// let mut g = Dinic::new(2);
/// g.add_edge(0, 1, 7);
/// assert_eq!(g.max_flow(0, 1), 7);
/// assert_eq!(min_cut_side(&g, 0), vec![true, false]);
/// ```
pub fn min_cut_side(graph: &Dinic, s: usize) -> Vec<bool> {
    let mut seen = vec![false; graph.adj.len()];
    seen[s] = true;
    let mut stack = vec![s];
    while let Some(u) = stack.pop() {
        for &e in &graph.adj[u] {
            let Edge { to, cap } = graph.edges[e];
            if cap > 0 && !seen[to] {
                seen[to] = true;
                stack.push(to);
            }
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds the four-vertex network used in several tests.
    fn simple() -> Dinic {
        let mut g = Dinic::new(4);
        g.add_edge(0, 1, 3);
        g.add_edge(0, 2, 2);
        g.add_edge(1, 2, 1);
        g.add_edge(1, 3, 2);
        g.add_edge(2, 3, 3);
        g
    }

    #[test]
    fn simple_network_flow() {
        assert_eq!(simple().max_flow(0, 3), 5);
    }

    #[test]
    fn clrs_network_flow() {
        let mut g = Dinic::new(6);
        for (u, v, c) in [
            (0, 1, 16),
            (0, 2, 13),
            (1, 2, 10),
            (2, 1, 4),
            (1, 3, 12),
            (3, 2, 9),
            (2, 4, 14),
            (4, 3, 7),
            (3, 5, 20),
            (4, 5, 4),
        ] {
            g.add_edge(u, v, c);
        }
        assert_eq!(g.max_flow(0, 5), 23);
    }

    #[test]
    fn unreachable_sink_has_zero_flow() {
        let mut g = Dinic::new(3);
        g.add_edge(0, 1, 5);
        assert_eq!(g.max_flow(0, 2), 0);
    }

    #[test]
    fn repeated_call_returns_only_new_flow() {
        let mut g = simple();
        assert_eq!(g.max_flow(0, 3), 5);
        assert_eq!(g.max_flow(0, 3), 0);
    }

    #[test]
    fn source_equal_to_sink_has_zero_flow() {
        assert_eq!(simple().max_flow(1, 1), 0);
    }

    #[test]
    fn parallel_edges_add_up() {
        let mut g = Dinic::new(2);
        g.add_edge(0, 1, 4);
        g.add_edge(0, 1, 6);
        assert_eq!(g.max_flow(0, 1), 10);
    }
    #[test]
    fn min_cut_separates_source_and_sink() {
        let mut g = simple();
        assert_eq!(g.max_flow(0, 3), 5);
        let side = min_cut_side(&g, 0);
        assert!(side[0]);
        assert!(!side[3]);
    }
}
