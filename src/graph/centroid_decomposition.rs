//! Centroid decomposition of a tree.

/// Splits a tree recursively at its centroids and returns, for each vertex,
/// its parent in the resulting centroid tree. The root of the centroid tree
/// has parent `None`.
///
/// Returns `None` if `adj` is empty, is not a tree, or contains an out-of-range
/// neighbour index.
pub fn centroid_decomposition(adj: &[Vec<usize>]) -> Option<Vec<Option<usize>>> {
    let n = adj.len();
    if n == 0
        || adj.iter().flatten().any(|&v| v >= n)
        || adj.iter().map(Vec::len).sum::<usize>() != 2 * (n - 1)
    {
        return None;
    }

    // The edge count alone does not rule out a cycle beside an isolated vertex,
    // so check that every vertex is reachable from 0.
    let mut seen = vec![false; n];
    let mut reached = 1;
    let mut pending = vec![0];
    seen[0] = true;
    while let Some(u) = pending.pop() {
        for &v in &adj[u] {
            if !seen[v] {
                seen[v] = true;
                reached += 1;
                pending.push(v);
            }
        }
    }
    if reached != n {
        return None;
    }

    let mut removed = vec![false; n];
    let mut tree_parent = vec![None; n];
    let mut par = vec![usize::MAX; n];
    let mut size = vec![0; n];
    // Pending components, each given by a start vertex and the centroid that
    // was removed just before it (its parent in the centroid tree).
    let mut stack: Vec<(usize, Option<usize>)> = vec![(0, None)];
    while let Some((start, up)) = stack.pop() {
        let c = find_centroid(adj, &removed, start, &mut par, &mut size);
        tree_parent[c] = up;
        removed[c] = true;
        for &v in &adj[c] {
            if !removed[v] {
                stack.push((v, Some(c)));
            }
        }
    }
    Some(tree_parent)
}

/// Returns a centroid of the component containing `start`, skipping removed
/// vertices. `par` and `size` are scratch buffers reused across calls.
fn find_centroid(
    adj: &[Vec<usize>],
    removed: &[bool],
    start: usize,
    par: &mut [usize],
    size: &mut [usize],
) -> usize {
    let mut order = vec![start];
    par[start] = usize::MAX;
    let mut head = 0;
    while head < order.len() {
        let u = order[head];
        head += 1;
        for &v in &adj[u] {
            if !removed[v] && v != par[u] {
                par[v] = u;
                order.push(v);
            }
        }
    }

    for &u in &order {
        size[u] = 1;
    }
    for &u in order.iter().rev() {
        if par[u] != usize::MAX {
            size[par[u]] += size[u];
        }
    }

    // Walk towards the heavy child until no child holds more than half.
    let total = order.len();
    let mut c = start;
    loop {
        let heavy = adj[c]
            .iter()
            .copied()
            .find(|&v| !removed[v] && v != par[c] && size[v] * 2 > total);
        match heavy {
            Some(v) => c = v,
            None => return c,
        }
    }
}
