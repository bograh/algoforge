//! Minimum spanning tree with Borůvka's algorithm.

/// Total weight and edges `(u, v, weight)` of a spanning tree or forest.
pub type Mst = (u64, Vec<(usize, usize, u64)>);

/// Returns a minimum spanning tree over `n` vertices from an undirected edge list.
///
/// Returns `None` if the graph is disconnected or an endpoint is out of range.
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
