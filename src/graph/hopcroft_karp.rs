//! Hopcroft-Karp bipartite matching.

use std::collections::VecDeque;

const NIL: usize = usize::MAX;
const INF: usize = usize::MAX;

/// Returns a maximum matching of the bipartite graph `adj`, where `adj[u]` lists the
/// right vertices adjacent to left vertex `u`. Entry `u` of the result is the right
/// vertex matched to `u`, if any.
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
