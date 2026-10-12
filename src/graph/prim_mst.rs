//! Minimum spanning tree with Prim's algorithm.
//!
//! Grows a single tree from a root. At each step the cheapest edge that leaves
//! the tree is added, which is safe by the cut property. A binary heap holds
//! candidate edges; entries that point into the tree are discarded when popped.
//!
//! - Time: O(E log V) with a binary heap
//! - Space: O(V + E)

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Total weight and edges `(from, to, weight)` of a spanning tree or forest.
pub type Mst = (u64, Vec<(usize, usize, u64)>);

/// Returns the total weight and tree edges `(from, to, weight)` of a minimum
/// spanning tree.
///
/// `adj` must be symmetric: every undirected edge appears in both lists.
/// Returns `None` if the graph is disconnected or contains an invalid index.
///
/// # Examples
///
/// ```
/// use algoforge::graph::prim_mst::prim_mst;
///
/// let adj = vec![
///     vec![(1, 1), (2, 4)],
///     vec![(0, 1), (2, 2)],
///     vec![(0, 4), (1, 2)],
/// ];
/// let (total, edges) = prim_mst(&adj).unwrap();
/// assert_eq!(total, 3);
/// assert_eq!(edges.len(), 2);
/// ```
pub fn prim_mst(adj: &[Vec<(usize, u64)>]) -> Option<Mst> {
    let n = adj.len();
    if adj.iter().flatten().any(|&(v, _)| v >= n) {
        return None;
    }
    if n == 0 {
        return Some((0, Vec::new()));
    }
    let mut in_tree = vec![false; n];
    let (total, edges) = grow(adj, 0, &mut in_tree);
    (edges.len() + 1 == n).then_some((total, edges))
}

/// Grows the tree containing `root` over vertices not yet in `in_tree`.
///
/// Always takes the cheapest edge leaving the tree. Returns the added weight
/// and the edges added.
fn grow(
    adj: &[Vec<(usize, u64)>],
    root: usize,
    in_tree: &mut [bool],
) -> (u64, Vec<(usize, usize, u64)>) {
    let mut total = 0;
    let mut edges = Vec::new();
    // Heap entries are (edge weight, vertex, vertex it was reached from).
    let mut frontier = BinaryHeap::new();
    frontier.push(Reverse((0u64, root, root)));
    while let Some(Reverse((w, v, from))) = frontier.pop() {
        if in_tree[v] {
            continue;
        }
        in_tree[v] = true;
        if v != from {
            total += w;
            edges.push((from, v, w));
        }
        for &(to, weight) in &adj[v] {
            if !in_tree[to] {
                frontier.push(Reverse((weight, to, v)));
            }
        }
    }
    (total, edges)
}

/// Returns a minimum spanning forest: one tree per connected component.
///
/// Unlike [`prim_mst`], disconnected graphs are accepted. Returns the total
/// weight and all tree edges, or `None` for an invalid index.
///
/// # Examples
///
/// ```
/// use algoforge::graph::prim_mst::prim_forest;
///
/// let adj = vec![vec![(1, 2)], vec![(0, 2)], vec![]];
/// assert_eq!(prim_forest(&adj).unwrap().0, 2);
/// ```
pub fn prim_forest(adj: &[Vec<(usize, u64)>]) -> Option<Mst> {
    let n = adj.len();
    if adj.iter().flatten().any(|&(v, _)| v >= n) {
        return None;
    }
    let mut in_tree = vec![false; n];
    let mut total = 0;
    let mut edges = Vec::new();
    for root in 0..n {
        if !in_tree[root] {
            let (w, mut added) = grow(adj, root, &mut in_tree);
            total += w;
            edges.append(&mut added);
        }
    }
    Some((total, edges))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn undirected(n: usize, edges: &[(usize, usize, u64)]) -> Vec<Vec<(usize, u64)>> {
        let mut adj = vec![Vec::new(); n];
        for &(u, v, w) in edges {
            adj[u].push((v, w));
            adj[v].push((u, w));
        }
        adj
    }

    #[test]
    fn finds_minimum_total_weight() {
        let adj = undirected(4, &[(0, 1, 1), (1, 2, 2), (2, 3, 3), (0, 3, 10), (0, 2, 5)]);
        let (total, edges) = prim_mst(&adj).unwrap();
        assert_eq!(total, 6);
        assert_eq!(edges.len(), 3);
    }

    #[test]
    fn tree_edges_connect_every_vertex() {
        let adj = undirected(5, &[(0, 1, 4), (1, 2, 1), (2, 3, 7), (3, 4, 2), (4, 0, 9)]);
        let (_, edges) = prim_mst(&adj).unwrap();
        let mut dsu: Vec<usize> = (0..5).collect();
        fn root(dsu: &[usize], mut x: usize) -> usize {
            while dsu[x] != x {
                x = dsu[x];
            }
            x
        }
        for &(u, v, _) in &edges {
            let (ru, rv) = (root(&dsu, u), root(&dsu, v));
            assert_ne!(ru, rv, "tree must not contain a cycle");
            dsu[ru] = rv;
        }
    }

    #[test]
    fn disconnected_graph_has_no_tree() {
        let adj = undirected(4, &[(0, 1, 1), (2, 3, 1)]);
        assert_eq!(prim_mst(&adj), None);
    }

    #[test]
    fn trivial_graphs() {
        assert_eq!(prim_mst(&[]), Some((0, vec![])));
        assert_eq!(prim_mst(&[vec![]]), Some((0, vec![])));
    }

    #[test]
    fn invalid_index_is_rejected() {
        assert_eq!(prim_mst(&[vec![(3, 1)], vec![]]), None);
    }

    #[test]
    fn forest_spans_each_component() {
        let adj = undirected(5, &[(0, 1, 2), (1, 2, 3), (3, 4, 5)]);
        let (total, edges) = prim_forest(&adj).unwrap();
        assert_eq!(total, 10);
        assert_eq!(edges.len(), 3);
    }

    #[test]
    fn forest_matches_tree_when_connected() {
        let adj = undirected(3, &[(0, 1, 1), (1, 2, 2), (0, 2, 3)]);
        assert_eq!(prim_forest(&adj).unwrap().0, prim_mst(&adj).unwrap().0);
    }
}
