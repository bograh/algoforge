//! Bridges of an undirected graph.
//!
//! A bridge is an edge whose removal increases the number of connected
//! components. A DFS assigns each vertex a discovery time and a `low` value:
//! the earliest discovery time reachable from its subtree using at most one
//! back edge. Tree edge `(p, v)` is a bridge exactly when `low[v] > disc[p]`,
//! meaning nothing in `v`'s subtree can reach `p` or an ancestor otherwise.
//!
//! Edges are tracked by index, so parallel edges are correctly treated as
//! non-bridges, and only the edge we came in on is skipped when walking back.
//! The DFS is iterative.
//!
//! - Time: O(V + E)
//! - Space: O(V + E)

/// Marks a vertex that has not been discovered yet, or a missing parent edge.
const UNSEEN: usize = usize::MAX;

/// Returns the indices of bridge edges: edges whose removal disconnects their
/// endpoints.
///
/// `edges` lists undirected `(u, v)` pairs; parallel edges are distinct edges.
/// Returns `None` if an endpoint is out of range.
///
/// # Examples
///
/// ```
/// use algoforge::graph::bridges::bridges;
///
/// let edges = [(0, 1), (1, 2), (2, 0), (2, 3)];
/// assert_eq!(bridges(4, &edges), Some(vec![3]));
/// assert_eq!(bridges(2, &[(0, 5)]), None);
/// ```
pub fn bridges(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let adj = incidence(n, edges)?;
    let mut disc = vec![UNSEEN; n];
    let mut low = vec![0; n];
    let mut timer = 0;
    let mut found = Vec::new();
    for root in 0..n {
        if disc[root] != UNSEEN {
            continue;
        }
        disc[root] = timer;
        low[root] = timer;
        timer += 1;
        // Stack entries are (vertex, parent edge id, next incidence index).
        let mut stack = vec![(root, UNSEEN, 0usize)];
        while let Some((v, parent_edge, i)) = stack.pop() {
            if let Some(&(to, eid)) = adj[v].get(i) {
                stack.push((v, parent_edge, i + 1));
                if eid == parent_edge {
                    continue;
                }
                if disc[to] == UNSEEN {
                    disc[to] = timer;
                    low[to] = timer;
                    timer += 1;
                    stack.push((to, eid, 0));
                } else {
                    low[v] = low[v].min(disc[to]);
                }
            } else if let Some(&(parent, _, _)) = stack.last() {
                low[parent] = low[parent].min(low[v]);
                if low[v] > disc[parent] {
                    found.push(parent_edge);
                }
            }
        }
    }
    found.sort_unstable();
    Some(found)
}

/// Builds `(neighbour, edge id)` lists for each vertex.
fn incidence(n: usize, edges: &[(usize, usize)]) -> Option<Vec<Vec<(usize, usize)>>> {
    let mut adj = vec![Vec::new(); n];
    for (id, &(u, v)) in edges.iter().enumerate() {
        if u >= n || v >= n {
            return None;
        }
        adj[u].push((v, id));
        adj[v].push((u, id));
    }
    Some(adj)
}

/// Returns the bridges as endpoint pairs `(u, v)`, in the order of `edges`.
///
/// Convenient when callers want to print or store the bridges themselves
/// rather than their indices.
///
/// # Examples
///
/// ```
/// use algoforge::graph::bridges::bridge_endpoints;
///
/// let edges = [(0, 1), (1, 2), (2, 0), (2, 3)];
/// assert_eq!(bridge_endpoints(4, &edges), Some(vec![(2, 3)]));
/// ```
pub fn bridge_endpoints(n: usize, edges: &[(usize, usize)]) -> Option<Vec<(usize, usize)>> {
    let found = bridges(n, edges)?;
    Some(found.into_iter().map(|i| edges[i]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_edge_of_a_path_is_a_bridge() {
        assert_eq!(bridges(4, &[(0, 1), (1, 2), (2, 3)]), Some(vec![0, 1, 2]));
    }

    #[test]
    fn cycle_has_no_bridges() {
        assert_eq!(bridges(3, &[(0, 1), (1, 2), (2, 0)]), Some(vec![]));
    }

    #[test]
    fn parallel_edges_are_not_bridges() {
        // Two parallel edges between 0 and 1, then a single edge to 2.
        assert_eq!(bridges(3, &[(0, 1), (0, 1), (1, 2)]), Some(vec![2]));
    }

    #[test]
    fn two_triangles_joined_by_one_edge() {
        let edges = [(0, 1), (1, 2), (2, 0), (3, 4), (4, 5), (5, 3), (2, 3)];
        assert_eq!(bridges(6, &edges), Some(vec![6]));
    }

    #[test]
    fn disconnected_components_are_handled() {
        assert_eq!(bridges(4, &[(0, 1), (2, 3)]), Some(vec![0, 1]));
    }

    #[test]
    fn invalid_endpoint_is_rejected() {
        assert_eq!(bridges(2, &[(0, 5)]), None);
    }

    #[test]
    fn self_loops_are_never_bridges() {
        assert_eq!(bridge_endpoints(2, &[(0, 0), (0, 1)]), Some(vec![(0, 1)]));
    }

    #[test]
    fn endpoints_match_indices() {
        let edges = [(0, 1), (1, 2), (2, 0), (2, 3)];
        assert_eq!(bridge_endpoints(4, &edges), Some(vec![(2, 3)]));
    }
}
