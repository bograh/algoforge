//! Maximum flow with the Edmonds-Karp algorithm.
//!
//! Repeatedly finds a shortest augmenting path from source to sink in the
//! residual network with BFS, and pushes as much flow as that path's bottleneck
//! allows. Reverse arcs let later augmentations undo earlier decisions. Always
//! choosing a shortest path (fewest arcs) bounds the number of augmentations by
//! O(V * E).
//!
//! - Time: O(V * E^2)
//! - Space: O(V + E)

use std::collections::VecDeque;

/// Returns the maximum flow from `source` to `sink` in a directed network.
///
/// `edges` are `(from, to, capacity)`. Returns `None` for out-of-range
/// vertices or if the total flow overflows `u64`.
///
/// # Examples
///
/// ```
/// use algoforge::graph::edmonds_karp::max_flow;
///
/// let edges = [(0, 1, 3), (0, 2, 2), (1, 3, 2), (2, 3, 3)];
/// assert_eq!(max_flow(4, &edges, 0, 3), Some(4));
/// ```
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

/// Returns the maximum flow together with a minimum cut.
///
/// The cut is a `Vec<bool>` where `true` marks vertices on the source side
/// after the flow saturates. Arcs from `true` to `false` vertices sum to the
/// flow value.
///
/// # Examples
///
/// ```
/// use algoforge::graph::edmonds_karp::min_cut;
///
/// let edges = [(0, 1, 3), (0, 2, 2), (1, 3, 2), (2, 3, 3)];
/// let (flow, side) = min_cut(4, &edges, 0, 3).unwrap();
/// assert_eq!(flow, 4);
/// // 0->2 and 1->3 are saturated, so only {0, 1} stay reachable.
/// assert_eq!(side, vec![true, true, false, false]);
/// ```
pub fn min_cut(
    n: usize,
    edges: &[(usize, usize, u64)],
    source: usize,
    sink: usize,
) -> Option<(u64, Vec<bool>)> {
    let (flow, net) = run(n, edges, source, sink)?;
    let mut reachable = vec![false; n];
    reachable[source] = true;
    let mut stack = vec![source];
    while let Some(u) = stack.pop() {
        for arc in &net.adj[u] {
            if arc.cap > 0 && !reachable[arc.to] {
                reachable[arc.to] = true;
                stack.push(arc.to);
            }
        }
    }
    Some((flow, reachable))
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

    #[test]
    fn min_cut_value_equals_max_flow() {
        let edges = [(0, 1, 3), (0, 2, 2), (1, 3, 2), (2, 3, 3)];
        let (flow, side) = min_cut(4, &edges, 0, 3).unwrap();
        assert_eq!(flow, 4);
        assert!(side[0] && !side[3]);
        let cut: u64 = edges
            .iter()
            .filter(|&&(u, v, _)| side[u] && !side[v])
            .map(|&(_, _, c)| c)
            .sum();
        assert_eq!(cut, flow);
    }

    #[test]
    fn min_cut_rejects_invalid_sink() {
        assert_eq!(min_cut(2, &[(0, 1, 1)], 0, 5), None);
    }
}
