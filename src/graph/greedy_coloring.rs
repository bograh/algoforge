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

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks that no edge joins two vertices of the same colour.
    fn is_proper(adj: &[Vec<usize>], color: &[usize]) -> bool {
        adj.iter()
            .enumerate()
            .all(|(u, nbrs)| nbrs.iter().all(|&v| color[u] != color[v]))
    }

    fn colours_used(color: &[usize]) -> usize {
        color.iter().copied().collect::<HashSet<_>>().len()
    }

    #[test]
    fn empty_graph_has_no_colours() {
        assert_eq!(greedy_coloring(&[]), Some(vec![]));
    }

    #[test]
    fn path_is_two_coloured() {
        let adj = vec![vec![1], vec![0, 2], vec![1, 3], vec![2]];
        let color = greedy_coloring(&adj).unwrap();
        assert!(is_proper(&adj, &color));
        assert_eq!(colours_used(&color), 2);
    }

    #[test]
    fn odd_cycle_needs_three_colours() {
        let adj = vec![vec![1, 4], vec![0, 2], vec![1, 3], vec![2, 4], vec![3, 0]];
        let color = greedy_coloring(&adj).unwrap();
        assert!(is_proper(&adj, &color));
        assert_eq!(colours_used(&color), 3);
    }

    #[test]
    fn complete_graph_uses_one_colour_per_vertex() {
        let n = 4;
        let adj: Vec<Vec<usize>> = (0..n)
            .map(|u| (0..n).filter(|&v| v != u).collect())
            .collect();
        let color = greedy_coloring(&adj).unwrap();
        assert!(is_proper(&adj, &color));
        assert_eq!(colours_used(&color), n);
    }

    #[test]
    fn rejects_self_loops_and_bad_indices() {
        assert_eq!(greedy_coloring(&[vec![0]]), None);
        assert_eq!(greedy_coloring(&[vec![3], vec![0]]), None);
    }
}
