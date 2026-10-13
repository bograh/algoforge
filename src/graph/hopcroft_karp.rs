//! Hopcroft-Karp bipartite matching.
//!
//! A matching pairs left and right vertices so that no vertex is used twice. An
//! augmenting path alternates unmatched and matched edges and starts and ends at
//! free vertices; flipping it grows the matching by one. Hopcroft and Karp run
//! phases in which a BFS finds the length of the shortest augmenting paths and a
//! DFS augments along a maximal disjoint set of them. Only O(sqrt V) phases are
//! needed, so the total work is bounded.
//!
//! - Time: O(E sqrt V)
//! - Space: O(V + E)
use std::collections::VecDeque;

const NIL: usize = usize::MAX;
const INF: usize = usize::MAX;

/// Returns a maximum matching of the bipartite graph `adj`, where `adj[u]` lists the
/// right vertices adjacent to left vertex `u`. Entry `u` of the result is the right
/// vertex matched to `u`, if any.
///
/// # Examples
///
/// ```
/// use algoforge::graph::hopcroft_karp::hopcroft_karp;
///
/// // Workers 0 and 1 both can do job 0; worker 1 can also do job 1.
/// let adj = vec![vec![0], vec![0, 1]];
/// assert_eq!(hopcroft_karp(&adj, 2), vec![Some(0), Some(1)]);
/// ```
pub fn hopcroft_karp(adj: &[Vec<usize>], right_count: usize) -> Vec<Option<usize>> {
    let mut pair_u = vec![NIL; adj.len()];
    let mut pair_v = vec![NIL; right_count];
    let mut dist = vec![INF; adj.len()];
    while bfs(adj, &pair_u, &pair_v, &mut dist) {
        for u in 0..adj.len() {
            if pair_u[u] == NIL {
                dfs(u, adj, &mut pair_u, &mut pair_v, &mut dist);
            }
        }
    }
    pair_u
        .into_iter()
        .map(|v| (v != NIL).then_some(v))
        .collect()
}

/// Layers the left vertices by distance from the free ones. Returns whether some
/// free right vertex can be reached, i.e. an augmenting path exists.
fn bfs(adj: &[Vec<usize>], pair_u: &[usize], pair_v: &[usize], dist: &mut [usize]) -> bool {
    let mut queue = VecDeque::new();
    for (u, d) in dist.iter_mut().enumerate() {
        if pair_u[u] == NIL {
            *d = 0;
            queue.push_back(u);
        } else {
            *d = INF;
        }
    }
    let mut found = false;
    while let Some(u) = queue.pop_front() {
        for &v in &adj[u] {
            let w = pair_v[v];
            if w == NIL {
                found = true;
            } else if dist[w] == INF {
                dist[w] = dist[u] + 1;
                queue.push_back(w);
            }
        }
    }
    found
}

/// Tries to find an augmenting path from left vertex `u` along the BFS layers.
fn dfs(
    u: usize,
    adj: &[Vec<usize>],
    pair_u: &mut [usize],
    pair_v: &mut [usize],
    dist: &mut [usize],
) -> bool {
    for &v in &adj[u] {
        let w = pair_v[v];
        if w == NIL || (dist[w] == dist[u] + 1 && dfs(w, adj, pair_u, pair_v, dist)) {
            pair_u[u] = v;
            pair_v[v] = u;
            return true;
        }
    }
    dist[u] = INF;
    false
}

/// Returns how many left vertices are matched in a matching produced by
/// [`hopcroft_karp`].
///
/// # Examples
///
/// ```
/// use algoforge::graph::hopcroft_karp::{hopcroft_karp, matching_size};
///
/// let m = hopcroft_karp(&[vec![0], vec![0]], 1);
/// assert_eq!(matching_size(&m), 1);
/// ```
pub fn matching_size(matching: &[Option<usize>]) -> usize {
    matching.iter().filter(|m| m.is_some()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Independent reference: simple augmenting-path matching (Kuhn's algorithm).
    fn kuhn(adj: &[Vec<usize>], right: usize) -> usize {
        fn try_kuhn(
            u: usize,
            adj: &[Vec<usize>],
            seen: &mut [bool],
            pair_v: &mut [Option<usize>],
        ) -> bool {
            for &v in &adj[u] {
                if !seen[v] {
                    seen[v] = true;
                    if pair_v[v].is_none_or(|w| try_kuhn(w, adj, seen, pair_v)) {
                        pair_v[v] = Some(u);
                        return true;
                    }
                }
            }
            false
        }
        let mut pair_v = vec![None; right];
        let mut count = 0;
        for u in 0..adj.len() {
            let mut seen = vec![false; right];
            if try_kuhn(u, adj, &mut seen, &mut pair_v) {
                count += 1;
            }
        }
        count
    }

    /// Checks that `m` is a valid matching in `adj`: every pair is an edge, and no right
    /// vertex is used twice.
    fn is_valid_matching(adj: &[Vec<usize>], m: &[Option<usize>], right: usize) -> bool {
        let mut used = vec![false; right];
        for (u, partner) in m.iter().enumerate() {
            if let Some(v) = *partner {
                if !adj[u].contains(&v) || used[v] {
                    return false;
                }
                used[v] = true;
            }
        }
        true
    }

    #[test]
    fn complete_bipartite_graph_matches_everyone() {
        let adj = vec![vec![0, 1, 2]; 3];
        let m = hopcroft_karp(&adj, 3);
        assert!(m.iter().all(Option::is_some));
        assert!(is_valid_matching(&adj, &m, 3));
    }

    #[test]
    fn augmenting_path_is_found() {
        // Greedy would match 0-0 and block 1; the optimum uses 0-1, 1-0, 2-2.
        let adj = vec![vec![0, 1], vec![0], vec![1, 2]];
        let m = hopcroft_karp(&adj, 3);
        assert_eq!(m.iter().flatten().count(), 3);
        assert!(is_valid_matching(&adj, &m, 3));
    }

    #[test]
    fn graph_without_edges_has_empty_matching() {
        let adj: Vec<Vec<usize>> = vec![vec![], vec![]];
        assert_eq!(hopcroft_karp(&adj, 2), vec![None, None]);
        assert!(hopcroft_karp(&[], 0).is_empty());
    }

    #[test]
    fn agrees_with_kuhn_on_pseudo_random_graphs() {
        let mut seed: u64 = 42;
        for _ in 0..200 {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let left = 1 + (seed >> 33) as usize % 8;
            let right = 1 + (seed >> 40) as usize % 8;
            let adj: Vec<Vec<usize>> = (0..left)
                .map(|u| {
                    (0..right)
                        .filter(|_| {
                            seed = seed
                                .wrapping_mul(6_364_136_223_846_793_005)
                                .wrapping_add(u as u64 + 1);
                            (seed >> 60) % 3 == 0
                        })
                        .collect()
                })
                .collect();
            let m = hopcroft_karp(&adj, right);
            assert!(is_valid_matching(&adj, &m, right));
            assert_eq!(m.iter().flatten().count(), kuhn(&adj, right));
        }
    }
    #[test]
    fn matching_size_counts_matched_pairs() {
        assert_eq!(matching_size(&[Some(1), None, Some(0)]), 2);
        assert_eq!(matching_size(&[]), 0);
        let adj = vec![vec![0], vec![0]];
        assert_eq!(matching_size(&hopcroft_karp(&adj, 1)), 1);
    }
}
