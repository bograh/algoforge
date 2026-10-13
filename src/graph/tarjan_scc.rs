//! Strongly connected components with Tarjan's algorithm.

/// Returns the strongly connected components of a directed graph.
///
/// Each component is a list of vertices. Components are returned in reverse
/// topological order of the condensation: a component appears before every
/// component that can reach it.
pub fn tarjan_scc(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    const UNVISITED: usize = usize::MAX;
    let n = adj.len();
    let mut index = vec![UNVISITED; n];
    let mut low = vec![0; n];
    let mut on_stack = vec![false; n];
    let mut stack = Vec::new();
    let mut components = Vec::new();
    let mut next_index = 0;

    for root in 0..n {
        if index[root] != UNVISITED {
            continue;
        }
        // Explicit call stack of (vertex, next neighbour index) replaces recursion.
        let mut calls = vec![(root, 0usize)];
        index[root] = next_index;
        low[root] = next_index;
        next_index += 1;
        stack.push(root);
        on_stack[root] = true;

        while let Some((v, i)) = calls.pop() {
            if let Some(&w) = adj[v].get(i) {
                calls.push((v, i + 1));
                if index[w] == UNVISITED {
                    index[w] = next_index;
                    low[w] = next_index;
                    next_index += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    calls.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            // All neighbours of v are processed.
            if low[v] == index[v] {
                let mut component = Vec::new();
                while let Some(w) = stack.pop() {
                    on_stack[w] = false;
                    component.push(w);
                    if w == v {
                        break;
                    }
                }
                components.push(component);
            }
            if let Some(&(parent, _)) = calls.last() {
                low[parent] = low[parent].min(low[v]);
            }
        }
    }
    components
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
        // {0,1,2} is a cycle, 3 is a sink reached from it, 4 is isolated.
        let adj = vec![vec![1], vec![2], vec![0, 3], vec![], vec![]];
        assert_eq!(
            sorted(tarjan_scc(&adj)),
            vec![vec![0, 1, 2], vec![3], vec![4]]
        );
    }

    #[test]
    fn dag_has_only_singletons() {
        let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
        let comps = tarjan_scc(&adj);
        assert_eq!(comps.len(), 4);
        assert!(comps.iter().all(|c| c.len() == 1));
    }

    #[test]
    fn two_cycles_joined_by_an_edge() {
        let adj = vec![vec![1], vec![0, 2], vec![3], vec![2]];
        assert_eq!(sorted(tarjan_scc(&adj)), vec![vec![0, 1], vec![2, 3]]);
    }

    #[test]
    fn reverse_topological_order() {
        // 0 -> 1 -> 2: sinks are emitted first.
        let adj = vec![vec![1], vec![2], vec![]];
        let comps = tarjan_scc(&adj);
        assert_eq!(comps, vec![vec![2], vec![1], vec![0]]);
    }

    #[test]
    fn empty_graph() {
        assert!(tarjan_scc(&[]).is_empty());
    }
}
