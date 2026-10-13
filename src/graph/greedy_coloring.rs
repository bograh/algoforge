//! Greedy vertex colouring of an undirected graph.

use std::collections::HashSet;

/// Colours the vertices of an undirected graph so that adjacent vertices get
/// different colours, visiting vertices in index order.
///
/// Returns `None` if a neighbour index is out of range or a vertex lists
/// itself as a neighbour.
pub fn greedy_coloring(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let n = adj.len();
    if adj
        .iter()
        .enumerate()
        .any(|(u, nbrs)| nbrs.iter().any(|&v| v == u || v >= n))
    {
        return None;
    }

    const NONE: usize = usize::MAX;
    let mut color = vec![NONE; n];
    for (u, nbrs) in adj.iter().enumerate() {
        let used: HashSet<usize> = nbrs
            .iter()
            .map(|&v| color[v])
            .filter(|&c| c != NONE)
            .collect();
        let mut c = 0;
        while used.contains(&c) {
            c += 1;
        }
        color[u] = c;
    }
    Some(color)
}
