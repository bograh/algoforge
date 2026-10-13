//! Hierholzer's Eulerian path.

/// Returns a sequence of vertices that uses every directed edge of `adj` exactly
/// once, or `None` if no such walk exists.
pub fn euler_path(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let n = adj.len();
    if n == 0 || adj.iter().flatten().any(|&v| v >= n) {
        return None;
    }
    let total_edges: usize = adj.iter().map(Vec::len).sum();
    let mut in_degree = vec![0i64; n];
    for &v in adj.iter().flatten() {
        in_degree[v] += 1;
    }
    // Start at the vertex with one extra outgoing edge, if there is one.
    let mut start = None;
    let mut extra_starts = 0;
    let mut extra_ends = 0;
    for u in 0..n {
        let balance = adj[u].len() as i64 - in_degree[u];
        match balance {
            0 => {}
            1 => {
                extra_starts += 1;
                start = Some(u);
            }
            -1 => extra_ends += 1,
            _ => return None,
        }
    }
    if extra_starts > 1 || extra_ends != extra_starts {
        return None;
    }
    let start = start
        .or_else(|| (0..n).find(|&u| !adj[u].is_empty()))
        .unwrap_or(0);

    // Walk greedily, and when stuck, splice the vertex into the output.
    let mut next_edge = vec![0usize; n];
    let mut stack = vec![start];
    let mut path = Vec::with_capacity(total_edges + 1);
    while let Some(&u) = stack.last() {
        if next_edge[u] < adj[u].len() {
            let v = adj[u][next_edge[u]];
            next_edge[u] += 1;
            stack.push(v);
        } else if let Some(done) = stack.pop() {
            path.push(done);
        }
    }
    path.reverse();
    // Every edge must be reached from the start.
    (path.len() == total_edges + 1).then_some(path)
}
