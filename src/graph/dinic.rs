//! Dinic's maximum flow.

use std::collections::VecDeque;

/// A directed flow network with integer capacities.
#[derive(Debug, Clone)]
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
