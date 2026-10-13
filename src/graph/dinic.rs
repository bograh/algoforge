//! Dinic's maximum flow.

/// A directed flow network with integer capacities.
pub struct Dinic {
    _n: usize,
}

impl Dinic {
    /// Creates a network with `n` vertices numbered `0..n` and no edges.
    pub fn new(n: usize) -> Self {
        Self { _n: n }
    }

    /// Adds a directed edge `u -> v` with capacity `cap`.
    pub fn add_edge(&mut self, _u: usize, _v: usize, _cap: i64) {
        todo!()
    }

    /// Returns the maximum flow from `s` to `t`.
    pub fn max_flow(&mut self, _s: usize, _t: usize) -> i64 {
        todo!()
    }
}
