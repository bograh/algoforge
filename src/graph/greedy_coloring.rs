//! Greedy vertex colouring of an undirected graph.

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
    // taken[c] == u means colour c is already used by a neighbour of u. Stamping
    // with the vertex id lets one buffer serve every vertex without clearing it.
    let mut taken = vec![NONE; n];
    for (u, nbrs) in adj.iter().enumerate() {
        for &v in nbrs {
            if color[v] != NONE {
                taken[color[v]] = u;
            }
        }
        // A vertex has at most n - 1 neighbours, so a free colour below n exists.
        let mut c = 0;
        while taken[c] == u {
            c += 1;
        }
        color[u] = c;
    }
    Some(color)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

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

    #[test]
    fn stamp_buffer_is_reused_safely_on_large_graphs() {
        // A star: the centre sees colour 0 from nobody, leaves all see colour 0 from the centre.
        let n = 1000;
        let mut adj = vec![Vec::new(); n];
        for leaf in 1..n {
            adj[0].push(leaf);
            adj[leaf].push(0);
        }
        let color = greedy_coloring(&adj).unwrap();
        assert_eq!(color[0], 0);
        assert!(color[1..].iter().all(|&c| c == 1));
        assert!(is_proper(&adj, &color));
    }

    #[test]
    fn long_path_stays_two_coloured() {
        let n = 2000;
        let adj: Vec<Vec<usize>> = (0..n)
            .map(|u| {
                let mut nbrs = Vec::new();
                if u > 0 {
                    nbrs.push(u - 1);
                }
                if u + 1 < n {
                    nbrs.push(u + 1);
                }
                nbrs
            })
            .collect();
        let color = greedy_coloring(&adj).unwrap();
        assert!(is_proper(&adj, &color));
        assert_eq!(colours_used(&color), 2);
    }
}
