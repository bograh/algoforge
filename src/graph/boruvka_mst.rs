//! Minimum spanning tree with Borůvka's algorithm.
//!
//! Works in rounds. Every component picks its cheapest edge to another
//! component, and all picked edges are added at once. Each round at least
//! halves the number of components, so there are O(log V) rounds. Ties are
//! broken by edge index, which keeps picks consistent and cycle-free.
//!
//! - Time: O(E log V)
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
/// use algoforge::graph::boruvka_mst::boruvka_mst;
///
/// let edges = [(0, 1, 1), (1, 2, 2), (0, 2, 3)];
/// let (total, tree) = boruvka_mst(3, &edges).unwrap();
/// assert_eq!(total, 3);
/// assert_eq!(tree.len(), 2);
/// ```
pub fn boruvka_mst(n: usize, edges: &[(usize, usize, u64)]) -> Option<Mst> {
    let (total, chosen) = boruvka(n, edges)?;
    (chosen.len() + 1 >= n).then_some((total, chosen))
}

/// Repeatedly lets every component pick its cheapest outgoing edge.
///
/// Edges are compared by `(weight, index)`, a total order, so the picks cannot
/// form cycles. Returns the total weight and chosen edges, or `None` for an
/// invalid index.
fn boruvka(n: usize, edges: &[(usize, usize, u64)]) -> Option<Mst> {
    if edges.iter().any(|&(u, v, _)| u >= n || v >= n) {
        return None;
    }
    let mut components = DisjointSet::new(n);
    let mut total = 0;
    let mut chosen = Vec::new();
    loop {
        let mut cheapest: Vec<Option<usize>> = vec![None; n];
        for (i, &(u, v, w)) in edges.iter().enumerate() {
            let (cu, cv) = (components.find(u), components.find(v));
            if cu == cv {
                continue;
            }
            for c in [cu, cv] {
                let better = match cheapest[c] {
                    None => true,
                    Some(j) => (w, i) < (edges[j].2, j),
                };
                if better {
                    cheapest[c] = Some(i);
                }
            }
        }
        let mut merged = false;
        for i in cheapest.into_iter().flatten() {
            let (u, v, w) = edges[i];
            if components.union(u, v) {
                total += w;
                chosen.push((u, v, w));
                merged = true;
            }
        }
        if !merged {
            break;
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
/// Accepts disconnected inputs. Returns `None` only for an out-of-range endpoint.
///
/// # Examples
///
/// ```
/// use algoforge::graph::boruvka_mst::boruvka_forest;
///
/// let edges = [(0, 1, 2), (2, 3, 5)];
/// assert_eq!(boruvka_forest(4, &edges).unwrap().0, 7);
/// ```
pub fn boruvka_forest(n: usize, edges: &[(usize, usize, u64)]) -> Option<Mst> {
    boruvka(n, edges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_minimum_total_weight() {
        let edges = [(0, 1, 1), (1, 2, 2), (2, 3, 3), (0, 3, 10), (0, 2, 5)];
        let (total, tree) = boruvka_mst(4, &edges).unwrap();
        assert_eq!(total, 6);
        assert_eq!(tree.len(), 3);
    }

    #[test]
    fn equal_weights_do_not_create_cycles() {
        let edges = [(0, 1, 1), (1, 2, 1), (2, 3, 1), (3, 0, 1), (0, 2, 1)];
        let (total, tree) = boruvka_mst(4, &edges).unwrap();
        assert_eq!(total, 3);
        assert_eq!(tree.len(), 3);
    }

    #[test]
    fn disconnected_graph_has_no_spanning_tree() {
        assert_eq!(boruvka_mst(3, &[(0, 1, 4)]), None);
    }

    #[test]
    fn trivial_graphs() {
        assert_eq!(boruvka_mst(0, &[]), Some((0, vec![])));
        assert_eq!(boruvka_mst(1, &[]), Some((0, vec![])));
    }

    #[test]
    fn invalid_endpoint_is_rejected() {
        assert_eq!(boruvka_mst(2, &[(1, 9, 1)]), None);
    }

    #[test]
    fn forest_handles_multiple_components() {
        let edges = [(0, 1, 2), (3, 4, 7), (4, 5, 1)];
        let (total, forest) = boruvka_forest(6, &edges).unwrap();
        assert_eq!(total, 10);
        assert_eq!(forest.len(), 3);
    }

    #[test]
    fn forest_matches_tree_when_connected() {
        let edges = [(0, 1, 4), (1, 2, 1), (0, 2, 2)];
        assert_eq!(boruvka_forest(3, &edges), boruvka_mst(3, &edges));
    }
}
