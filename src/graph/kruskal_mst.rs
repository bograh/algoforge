//! Minimum spanning tree with Kruskal's algorithm.
//!
//! Sorts all edges by weight and adds each one that connects two different
//! components, tracked with a disjoint-set (union-find) structure. Path halving
//! and union by size keep the set operations almost constant time. Rejecting
//! edges within a component prevents cycles, so the result is a tree.
//!
//! - Time: O(E log E) for the sort, plus near-linear union-find work
//! - Space: O(V + E)

/// Total weight and edges `(u, v, weight)` of a spanning tree or forest.
pub type Mst = (u64, Vec<(usize, usize, u64)>);

/// Returns a minimum spanning tree over `n` vertices from an undirected edge list.
///
/// Returns `None` if the graph is disconnected or an endpoint is out of range.
///
/// # Examples
///
/// ```
/// use algoforge::graph::kruskal_mst::kruskal_mst;
///
/// let edges = [(0, 1, 1), (1, 2, 2), (0, 2, 3)];
/// let (total, tree) = kruskal_mst(3, &edges).unwrap();
/// assert_eq!(total, 3);
/// assert_eq!(tree.len(), 2);
/// ```
pub fn kruskal_mst(n: usize, edges: &[(usize, usize, u64)]) -> Option<Mst> {
    let (total, chosen) = kruskal(n, edges)?;
    (chosen.len() + 1 >= n).then_some((total, chosen))
}

/// Sorts edges by weight and adds each one that joins two different components.
///
/// Returns the total weight and chosen edges, or `None` for an invalid index.
fn kruskal(n: usize, edges: &[(usize, usize, u64)]) -> Option<Mst> {
    if edges.iter().any(|&(u, v, _)| u >= n || v >= n) {
        return None;
    }
    let mut sorted = edges.to_vec();
    sorted.sort_by_key(|&(_, _, w)| w);
    let mut components = DisjointSet::new(n);
    let mut total = 0;
    let mut chosen = Vec::new();
    for (u, v, w) in sorted {
        if components.union(u, v) {
            total += w;
            chosen.push((u, v, w));
        }
    }
    Some((total, chosen))
}

/// Union-find with path halving and union by size.
struct DisjointSet {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl DisjointSet {
    fn new(n: usize) -> Self {
        DisjointSet {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    /// Merges the sets of `a` and `b`. Returns `false` if they were already joined.
    fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        true
    }
}

/// Returns a minimum spanning forest: a spanning tree for every component.
///
/// Unlike [`kruskal_mst`], disconnected inputs are accepted. Returns `None`
/// only for an out-of-range endpoint.
///
/// # Examples
///
/// ```
/// use algoforge::graph::kruskal_mst::kruskal_forest;
///
/// let edges = [(0, 1, 2), (2, 3, 5)];
/// let (total, forest) = kruskal_forest(4, &edges).unwrap();
/// assert_eq!(total, 7);
/// assert_eq!(forest.len(), 2);
/// ```
pub fn kruskal_forest(n: usize, edges: &[(usize, usize, u64)]) -> Option<Mst> {
    kruskal(n, edges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_minimum_total_weight() {
        let edges = [(0, 1, 1), (1, 2, 2), (2, 3, 3), (0, 3, 10), (0, 2, 5)];
        let (total, tree) = kruskal_mst(4, &edges).unwrap();
        assert_eq!(total, 6);
        assert_eq!(tree.len(), 3);
    }

    #[test]
    fn skips_edges_that_form_cycles() {
        // Triangle with equal weights: exactly two edges are kept.
        let edges = [(0, 1, 5), (1, 2, 5), (2, 0, 5)];
        let (total, tree) = kruskal_mst(3, &edges).unwrap();
        assert_eq!(total, 10);
        assert_eq!(tree.len(), 2);
    }

    #[test]
    fn disconnected_graph_has_no_spanning_tree() {
        assert_eq!(kruskal_mst(4, &[(0, 1, 1), (2, 3, 1)]), None);
    }

    #[test]
    fn trivial_graphs() {
        assert_eq!(kruskal_mst(0, &[]), Some((0, vec![])));
        assert_eq!(kruskal_mst(1, &[]), Some((0, vec![])));
    }

    #[test]
    fn invalid_endpoint_is_rejected() {
        assert_eq!(kruskal_mst(2, &[(0, 2, 1)]), None);
    }

    #[test]
    fn forest_keeps_one_tree_per_component() {
        let edges = [(0, 1, 2), (1, 2, 3), (3, 4, 1), (0, 2, 9)];
        let (total, forest) = kruskal_forest(6, &edges).unwrap();
        assert_eq!(total, 6);
        assert_eq!(forest.len(), 3);
    }

    #[test]
    fn forest_agrees_with_tree_when_connected() {
        let edges = [(0, 1, 1), (1, 2, 2), (0, 2, 3)];
        assert_eq!(kruskal_forest(3, &edges), kruskal_mst(3, &edges));
    }

    #[test]
    fn forest_still_rejects_bad_endpoints() {
        assert_eq!(kruskal_forest(2, &[(5, 0, 1)]), None);
    }
}
