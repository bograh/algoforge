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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangle_has_a_cycle() {
        assert_eq!(
            has_undirected_cycle(3, &[(0, 1), (1, 2), (2, 0)]),
            Some(true)
        );
    }

    #[test]
    fn path_is_a_forest() {
        assert_eq!(
            has_undirected_cycle(4, &[(0, 1), (1, 2), (2, 3)]),
            Some(false)
        );
    }

    #[test]
    fn parallel_edges_form_a_cycle() {
        assert_eq!(has_undirected_cycle(2, &[(0, 1), (1, 0)]), Some(true));
    }

    #[test]
    fn self_loop_is_a_cycle() {
        assert_eq!(has_undirected_cycle(1, &[(0, 0)]), Some(true));
    }

    #[test]
    fn cycle_in_one_component_is_enough() {
        let edges = [(0, 1), (2, 3), (3, 4), (4, 2)];
        assert_eq!(has_undirected_cycle(5, &edges), Some(true));
    }

    #[test]
    fn empty_graph_and_invalid_endpoint() {
        assert_eq!(has_undirected_cycle(0, &[]), Some(false));
        assert_eq!(has_undirected_cycle(2, &[(0, 2)]), None);
    }
}
