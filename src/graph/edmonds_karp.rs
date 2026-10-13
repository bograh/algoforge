//! Maximum flow with the Edmonds-Karp algorithm.

use std::collections::VecDeque;

/// Returns the maximum flow from `source` to `sink` in a directed network.
///
/// `edges` are `(from, to, capacity)`. Returns `None` for out-of-range
/// vertices or if the total flow overflows `u64`.
pub fn max_flow(
    n: usize,
    edges: &[(usize, usize, u64)],
    source: usize,
    sink: usize,
) -> Option<u64> {
    run(n, edges, source, sink).map(|(flow, _)| flow)
}

/// Residual arc. `rev` is the index of the paired reverse arc in the target's list.
#[derive(Clone, Copy)]
struct Arc {
    to: usize,
    cap: u64,
    rev: usize,
}

/// Residual network with paired forward and reverse arcs.
pub(crate) struct Network {
    adj: Vec<Vec<Arc>>,
}

impl Network {
    fn new(n: usize) -> Self {
        Network {
            adj: vec![Vec::new(); n],
        }
    }

    /// Adds a directed arc with its zero-capacity reverse. Self-loops carry no flow and are skipped.
    fn add_edge(&mut self, u: usize, v: usize, cap: u64) {
        if u == v {
            return;
        }
        let forward = self.adj[u].len();
        let backward = self.adj[v].len();
        self.adj[u].push(Arc {
            to: v,
            cap,
            rev: backward,
        });
        self.adj[v].push(Arc {
            to: u,
            cap: 0,
            rev: forward,
        });
    }
}

/// Runs Edmonds-Karp and returns the flow value with the final residual network.
pub(crate) fn run(
    n: usize,
    edges: &[(usize, usize, u64)],
    source: usize,
    sink: usize,
) -> Option<(u64, Network)> {
    if source >= n || sink >= n || edges.iter().any(|&(u, v, _)| u >= n || v >= n) {
        return None;
    }
    let mut net = Network::new(n);
    for &(u, v, cap) in edges {
        net.add_edge(u, v, cap);
    }
    let mut flow: u64 = 0;
    if source == sink {
        return Some((flow, net));
    }
    loop {
        // BFS for the shortest augmenting path, remembering (previous vertex, arc index).
        let mut prev: Vec<Option<(usize, usize)>> = vec![None; n];
        prev[source] = Some((source, usize::MAX));
        let mut queue = VecDeque::from([source]);
        while let Some(u) = queue.pop_front() {
            if u == sink {
                break;
            }
            for (i, arc) in net.adj[u].iter().enumerate() {
                if arc.cap > 0 && prev[arc.to].is_none() {
                    prev[arc.to] = Some((u, i));
                    queue.push_back(arc.to);
                }
            }
        }
        if prev[sink].is_none() {
            break;
        }
        let mut bottleneck = u64::MAX;
        let mut v = sink;
        while v != source {
            let (u, i) = prev[v]?;
            bottleneck = bottleneck.min(net.adj[u][i].cap);
            v = u;
        }
        v = sink;
        while v != source {
            let (u, i) = prev[v]?;
            let rev = net.adj[u][i].rev;
            net.adj[u][i].cap -= bottleneck;
            net.adj[v][rev].cap += bottleneck;
            v = u;
        }
        flow = flow.checked_add(bottleneck)?;
    }
    Some((flow, net))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_six_node_network() {
        let edges = [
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
        ];
        assert_eq!(max_flow(6, &edges, 0, 5), Some(23));
    }

    #[test]
    fn parallel_arcs_add_up() {
        let edges = [(0, 1, 3), (0, 1, 4)];
        assert_eq!(max_flow(2, &edges, 0, 1), Some(7));
    }

    #[test]
    fn disconnected_sink_has_zero_flow() {
        let edges = [(0, 1, 5)];
        assert_eq!(max_flow(3, &edges, 0, 2), Some(0));
    }

    #[test]
    fn bottleneck_limits_the_flow() {
        let edges = [(0, 1, 100), (1, 2, 1), (2, 3, 100)];
        assert_eq!(max_flow(4, &edges, 0, 3), Some(1));
    }

    #[test]
    fn source_equal_sink_and_invalid_vertices() {
        assert_eq!(max_flow(2, &[(0, 1, 5)], 1, 1), Some(0));
        assert_eq!(max_flow(2, &[(0, 1, 5)], 0, 9), None);
    }
}
