//! Centroid decomposition of a tree.
//!
//! A centroid is a vertex whose removal leaves no component with more than
//! half of the tree's vertices. The decomposition removes a centroid, then
//! recurses into each remaining component. The removed vertices form a new tree,
//! the centroid tree, whose depth is at most `floor(log2 n)`, because each
//! component is at most half the size of the one above it.
//!
//! Each level finds centroids with two linear passes over the components it
//! touches. Total work is O(n log n) time. Space is O(n) for the parent,
//! removal and scratch arrays.
//!
//! The input is an adjacency list for a tree, with each edge listed in both
//! directions.

/// Splits a tree recursively at its centroids and returns, for each vertex,
/// its parent in the resulting centroid tree. The root of the centroid tree
/// has parent `None`.
///
/// Returns `None` if `adj` is empty, is not a tree, or contains an out-of-range
/// neighbour index.
///
/// # Examples
///
/// ```
/// use algoforge::graph::centroid_decomposition::centroid_decomposition;
///
/// // The path 0 - 1 - 2 is split at its middle vertex.
/// let adj = vec![vec![1], vec![0, 2], vec![1]];
/// assert_eq!(
///     centroid_decomposition(&adj),
///     Some(vec![Some(1), None, Some(1)])
/// );
/// ```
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

/// Depth of each vertex in the centroid tree (the root is at depth 0), or
/// `None` under the same conditions as [`centroid_decomposition`].
///
/// # Examples
///
/// ```
/// use algoforge::graph::centroid_decomposition::centroid_depths;
///
/// let adj = vec![vec![1], vec![0, 2], vec![1]];
/// assert_eq!(centroid_depths(&adj), Some(vec![1, 0, 1]));
/// ```
pub fn centroid_depths(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let parents = centroid_decomposition(adj)?;
    let depths = (0..parents.len())
        .map(|v| {
            let mut depth = 0;
            let mut u = v;
            while let Some(p) = parents[u] {
                depth += 1;
                u = p;
            }
            depth
        })
        .collect();
    Some(depths)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Number of centroid-tree ancestors of `v`.
    fn centroid_depth(parents: &[Option<usize>], v: usize) -> usize {
        let mut depth = 0;
        let mut u = v;
        while let Some(p) = parents[u] {
            depth += 1;
            u = p;
        }
        depth
    }

    fn path(n: usize) -> Vec<Vec<usize>> {
        (0..n)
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
            .collect()
    }

    #[test]
    fn single_vertex_is_its_own_root() {
        assert_eq!(centroid_decomposition(&[vec![]]), Some(vec![None]));
    }

    #[test]
    fn path_is_split_at_its_middle() {
        let parents = centroid_decomposition(&path(7)).unwrap();
        assert_eq!(parents[3], None);
        assert_eq!(parents[1], Some(3));
        assert_eq!(parents[5], Some(3));
    }

    #[test]
    fn star_is_rooted_at_its_centre() {
        let adj = vec![vec![1, 2, 3, 4], vec![0], vec![0], vec![0], vec![0]];
        let parents = centroid_decomposition(&adj).unwrap();
        assert_eq!(parents[0], None);
        assert!(parents[1..].iter().all(|&p| p == Some(0)));
    }

    #[test]
    fn rejects_forests_cycles_and_bad_indices() {
        assert_eq!(centroid_decomposition(&[]), None);
        // A triangle plus an isolated vertex has the right edge count but is
        // not connected.
        let forest = vec![vec![1, 2], vec![0, 2], vec![0, 1], vec![]];
        assert_eq!(centroid_decomposition(&forest), None);
        // A 4-cycle has too many edges for a tree.
        let cycle = vec![vec![1, 3], vec![0, 2], vec![1, 3], vec![2, 0]];
        assert_eq!(centroid_decomposition(&cycle), None);
        assert_eq!(centroid_decomposition(&[vec![5], vec![0]]), None);
    }

    #[test]
    fn centroid_tree_depth_is_logarithmic() {
        // Fixed-seed LCG: vertex i attaches to a random earlier vertex.
        let mut state: u64 = 0x0123_4567_89ab_cdef;
        let mut next = move |bound: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((state >> 33) as usize) % bound
        };
        for n in [1, 2, 5, 17, 64, 200] {
            let mut adj = vec![Vec::new(); n];
            for v in 1..n {
                let p = next(v);
                adj[v].push(p);
                adj[p].push(v);
            }
            let parents = centroid_decomposition(&adj).unwrap();
            assert_eq!(parents.iter().filter(|p| p.is_none()).count(), 1);
            let limit = (usize::BITS - n.leading_zeros()) as usize;
            for v in 0..n {
                assert!(centroid_depth(&parents, v) < limit, "n = {n}, v = {v}");
            }
        }
    }

    #[test]
    fn depths_match_parent_chains() {
        let depths = centroid_depths(&path(7)).unwrap();
        assert_eq!(depths[3], 0);
        assert_eq!(depths[1], 1);
        assert_eq!(depths[0], 2);
        assert_eq!(centroid_depths(&[]), None);
    }
}
