//! Cycle detection in undirected graphs with union-find.

/// Returns `Some(true)` if the undirected graph has a cycle, `Some(false)` if
/// it is a forest, and `None` if an endpoint is out of range.
///
/// `edges` lists undirected `(u, v)` pairs; parallel edges form a cycle.
pub fn has_undirected_cycle(n: usize, edges: &[(usize, usize)]) -> Option<bool> {
    scan(n, edges).map(|(cyclic, _)| cyclic)
}

/// Adds edges in order to a union-find. Returns whether any edge closed a
/// cycle, and the indices of the edges that were kept as a spanning forest.
fn scan(n: usize, edges: &[(usize, usize)]) -> Option<(bool, Vec<usize>)> {
    if edges.iter().any(|&(u, v)| u >= n || v >= n) {
        return None;
    }
    let mut parent: Vec<usize> = (0..n).collect();
    let mut size = vec![1usize; n];
    let mut kept = Vec::new();
    let mut cyclic = false;
    for (i, &(u, v)) in edges.iter().enumerate() {
        let (mut ru, mut rv) = (find(&mut parent, u), find(&mut parent, v));
        if ru == rv {
            cyclic = true;
            continue;
        }
        if size[ru] < size[rv] {
            std::mem::swap(&mut ru, &mut rv);
        }
        parent[rv] = ru;
        size[ru] += size[rv];
        kept.push(i);
    }
    Some((cyclic, kept))
}

/// Finds the root of `x`, halving paths along the way.
fn find(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}
