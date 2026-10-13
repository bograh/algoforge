//! Bipartite checking by two-colouring.

use std::collections::VecDeque;

/// Returns a two-colouring of an undirected graph, or `None` if the graph is
/// not bipartite.
///
/// `adj` must be symmetric. Each colour is `false` or `true`, and each edge
/// joins vertices of different colours. Returns `None` for out-of-range
/// neighbours too.
pub fn two_colour(adj: &[Vec<usize>]) -> Option<Vec<bool>> {
    let n = adj.len();
    if adj.iter().flatten().any(|&v| v >= n) {
        return None;
    }
    let mut colour: Vec<Option<bool>> = vec![None; n];
    let mut queue = VecDeque::new();
    for start in 0..n {
        if colour[start].is_some() {
            continue;
        }
        colour[start] = Some(false);
        queue.push_back(start);
        while let Some(u) = queue.pop_front() {
            let next = !colour[u]?;
            for &v in &adj[u] {
                match colour[v] {
                    None => {
                        colour[v] = Some(next);
                        queue.push_back(v);
                    }
                    Some(c) if c == next => {}
                    Some(_) => return None,
                }
            }
        }
    }
    colour.into_iter().collect()
}
