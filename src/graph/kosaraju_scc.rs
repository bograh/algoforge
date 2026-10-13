//! Strongly connected components with Kosaraju's algorithm.

/// Returns the strongly connected components of a directed graph.
///
/// Components are returned in topological order of the condensation: a
/// component appears before every component it can reach.
pub fn kosaraju_scc(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let n = adj.len();
    let reversed = transpose(adj);
    let mut assigned = vec![false; n];
    let mut components = Vec::new();
    // Vertices finishing last sit in source components, so they seed the
    // second pass, which walks the reversed graph.
    for &root in finish_order(adj).iter().rev() {
        if assigned[root] {
            continue;
        }
        assigned[root] = true;
        let mut component = Vec::new();
        let mut stack = vec![root];
        while let Some(v) = stack.pop() {
            component.push(v);
            for &w in &reversed[v] {
                if !assigned[w] {
                    assigned[w] = true;
                    stack.push(w);
                }
            }
        }
        components.push(component);
    }
    components
}

/// Vertices in DFS finishing order over the whole graph (postorder).
fn finish_order(adj: &[Vec<usize>]) -> Vec<usize> {
    let n = adj.len();
    let mut seen = vec![false; n];
    let mut order = Vec::with_capacity(n);
    for root in 0..n {
        if seen[root] {
            continue;
        }
        seen[root] = true;
        let mut stack = vec![(root, 0usize)];
        while let Some((v, i)) = stack.pop() {
            if let Some(&w) = adj[v].get(i) {
                stack.push((v, i + 1));
                if !seen[w] {
                    seen[w] = true;
                    stack.push((w, 0));
                }
            } else {
                order.push(v);
            }
        }
    }
    order
}

/// Reverses every edge of the graph.
fn transpose(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut rev = vec![Vec::new(); adj.len()];
    for (u, targets) in adj.iter().enumerate() {
        for &v in targets {
            rev[v].push(u);
        }
    }
    rev
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut comps: Vec<Vec<usize>>) -> Vec<Vec<usize>> {
        for c in comps.iter_mut() {
            c.sort_unstable();
        }
        comps.sort();
        comps
    }

    #[test]
    fn finds_cycles_and_singletons() {
        let adj = vec![vec![1], vec![2], vec![0, 3], vec![], vec![]];
        assert_eq!(
            sorted(kosaraju_scc(&adj)),
            vec![vec![0, 1, 2], vec![3], vec![4]]
        );
    }

    #[test]
    fn dag_has_only_singletons() {
        let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
        let comps = kosaraju_scc(&adj);
        assert_eq!(comps.len(), 4);
        assert!(comps.iter().all(|c| c.len() == 1));
    }

    #[test]
    fn two_cycles_joined_by_an_edge() {
        let adj = vec![vec![1], vec![0, 2], vec![3], vec![2]];
        assert_eq!(sorted(kosaraju_scc(&adj)), vec![vec![0, 1], vec![2, 3]]);
    }

    #[test]
    fn topological_order_of_components() {
        // 0 -> 1 -> 2: sources come first.
        let adj = vec![vec![1], vec![2], vec![]];
        assert_eq!(kosaraju_scc(&adj), vec![vec![0], vec![1], vec![2]]);
    }

    #[test]
    fn empty_graph() {
        assert!(kosaraju_scc(&[]).is_empty());
    }
}
