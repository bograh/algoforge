//! Articulation points (cut vertices) of an undirected graph.
//!
//! A vertex is a cut vertex if removing it disconnects part of its component.
//! The low-link DFS used for bridges applies here too. For a non-root vertex
//! `p` with DFS child `v`, `p` is a cut vertex when `low[v] >= disc[p]`: the
//! subtree of `v` cannot reach above `p`. The DFS root is a cut vertex when it
//! has at least two DFS children. Parallel edges do not hide a cut vertex,
//! because the parent edge is skipped by its index.
//!
//! - Time: O(V + E)
//! - Space: O(V + E)

/// Marks a vertex that has not been discovered yet, or a missing parent edge.
const UNSEEN: usize = usize::MAX;

/// Returns the vertices whose removal increases the number of connected
/// components, in increasing order.
///
/// `edges` lists undirected `(u, v)` pairs. Returns `None` if an endpoint is
/// out of range.
///
/// # Examples
///
/// ```
/// use algoforge::graph::articulation_points::articulation_points;
///
/// let edges = [(0, 1), (1, 2), (2, 3)];
/// assert_eq!(articulation_points(4, &edges), Some(vec![1, 2]));
/// assert_eq!(articulation_points(3, &[(0, 1), (1, 2), (2, 0)]), Some(vec![]));
/// ```
pub fn articulation_points(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    analyse(n, edges).map(|analysis| analysis.points)
}

/// Result of the low-link pass.
struct Analysis {
    points: Vec<usize>,
    components: usize,
}

/// Runs an iterative DFS from every unvisited vertex and records cut vertices.
fn analyse(n: usize, edges: &[(usize, usize)]) -> Option<Analysis> {
    let adj = incidence(n, edges)?;
    let mut disc = vec![UNSEEN; n];
    let mut low = vec![0; n];
    let mut parent_edge = vec![UNSEEN; n];
    let mut children = vec![0usize; n];
    let mut is_cut = vec![false; n];
    let mut timer = 0;
    let mut components = 0;

    for root in 0..n {
        if disc[root] != UNSEEN {
            continue;
        }
        components += 1;
        disc[root] = timer;
        low[root] = timer;
        timer += 1;
        let mut stack = vec![(root, 0usize)];
        while let Some((v, i)) = stack.pop() {
            if let Some(&(to, eid)) = adj[v].get(i) {
                stack.push((v, i + 1));
                if eid == parent_edge[v] {
                    continue;
                }
                if disc[to] == UNSEEN {
                    disc[to] = timer;
                    low[to] = timer;
                    timer += 1;
                    parent_edge[to] = eid;
                    children[v] += 1;
                    stack.push((to, 0));
                } else {
                    low[v] = low[v].min(disc[to]);
                }
            } else if let Some(&(parent, _)) = stack.last() {
                low[parent] = low[parent].min(low[v]);
                // A non-root parent separates v's subtree when low[v] >= disc[parent].
                if parent_edge[parent] != UNSEEN && low[v] >= disc[parent] {
                    is_cut[parent] = true;
                }
            }
        }
    }

    // The DFS root is a cut vertex exactly when it has two or more children.
    for v in 0..n {
        if parent_edge[v] == UNSEEN && children[v] >= 2 {
            is_cut[v] = true;
        }
    }
    let points = (0..n).filter(|&v| is_cut[v]).collect();
    Some(Analysis { points, components })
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

/// Returns `true` if the graph is connected and has no cut vertex, which for
/// graphs with at least three vertices is the definition of biconnected.
///
/// Returns `None` for an out-of-range endpoint. Graphs with fewer than three
/// vertices are never reported as biconnected.
///
/// # Examples
///
/// ```
/// use algoforge::graph::articulation_points::is_biconnected;
///
/// assert_eq!(is_biconnected(3, &[(0, 1), (1, 2), (2, 0)]), Some(true));
/// assert_eq!(is_biconnected(3, &[(0, 1), (1, 2)]), Some(false));
/// ```
pub fn is_biconnected(n: usize, edges: &[(usize, usize)]) -> Option<bool> {
    let analysis = analyse(n, edges)?;
    Some(n >= 3 && analysis.components == 1 && analysis.points.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn middle_of_a_path_is_a_cut_vertex() {
        assert_eq!(
            articulation_points(4, &[(0, 1), (1, 2), (2, 3)]),
            Some(vec![1, 2])
        );
    }

    #[test]
    fn cycle_has_no_cut_vertices() {
        assert_eq!(
            articulation_points(4, &[(0, 1), (1, 2), (2, 3), (3, 0)]),
            Some(vec![])
        );
    }

    #[test]
    fn star_centre_is_a_cut_vertex() {
        assert_eq!(
            articulation_points(4, &[(0, 1), (0, 2), (0, 3)]),
            Some(vec![0])
        );
    }

    #[test]
    fn root_with_two_subtrees_is_a_cut_vertex() {
        // Path 3-1-0-2-4: DFS from 0 gives it two children, and 1 and 2 also split the path.
        let edges = [(0, 1), (0, 2), (1, 3), (2, 4)];
        assert_eq!(articulation_points(5, &edges), Some(vec![0, 1, 2]));
        // Star rooted at 0 with two leaves: only the centre is a cut vertex.
        assert_eq!(articulation_points(3, &[(0, 1), (0, 2)]), Some(vec![0]));
    }

    #[test]
    fn parallel_edges_do_not_hide_cut_vertices() {
        assert_eq!(
            articulation_points(3, &[(0, 1), (0, 1), (1, 2)]),
            Some(vec![1])
        );
    }

    #[test]
    fn invalid_endpoint_is_rejected() {
        assert_eq!(articulation_points(2, &[(0, 4)]), None);
    }

    #[test]
    fn biconnected_cycle() {
        assert_eq!(is_biconnected(3, &[(0, 1), (1, 2), (2, 0)]), Some(true));
    }

    #[test]
    fn path_and_disconnected_graphs_are_not_biconnected() {
        assert_eq!(is_biconnected(3, &[(0, 1), (1, 2)]), Some(false));
        assert_eq!(is_biconnected(4, &[(0, 1), (1, 2), (2, 0)]), Some(false));
        assert_eq!(is_biconnected(2, &[(0, 1)]), Some(false));
    }
}
