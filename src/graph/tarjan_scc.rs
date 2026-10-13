//! Strongly connected components with Tarjan's algorithm.
//!
//! A single depth-first search assigns each vertex a discovery index and a
//! `low` value: the smallest index reachable through the DFS subtree plus at
//! most one back edge into the stack. When a vertex's `low` equals its own
//! index, it is the root of a component, and every vertex above it on the
//! stack belongs to that component. The DFS here is iterative so deep graphs
//! do not overflow the call stack.
//!
//! - Time: O(V + E)
//! - Space: O(V)

/// Returns the strongly connected components of a directed graph.
///
/// Each component is a list of vertices. Components are returned in reverse
/// topological order of the condensation: a component appears before every
/// component that can reach it.
///
/// # Examples
///
/// ```
/// use algoforge::graph::tarjan_scc::tarjan_scc;
///
/// let adj = vec![vec![1], vec![2], vec![0, 3], vec![]];
/// let comps = tarjan_scc(&adj);
/// assert_eq!(comps.len(), 2);
/// assert_eq!(comps[0], vec![3]);
/// assert_eq!(comps[1].len(), 3);
/// ```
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

/// Returns the component id of every vertex and the condensation DAG.
///
/// Component ids follow the order of [`tarjan_scc`]: every edge of the DAG
/// goes from a higher id to a lower id. Parallel edges between components are
/// merged, and edges inside a component are dropped.
///
/// # Examples
///
/// ```
/// use algoforge::graph::tarjan_scc::condensation;
///
/// let adj = vec![vec![1], vec![0, 2], vec![]];
/// let (id, dag) = condensation(&adj);
/// assert_eq!(id[0], id[1]);
/// assert_eq!(dag[id[0]], vec![id[2]]);
/// ```
pub fn condensation(adj: &[Vec<usize>]) -> (Vec<usize>, Vec<Vec<usize>>) {
    let components = tarjan_scc(adj);
    let mut id = vec![0; adj.len()];
    for (c, members) in components.iter().enumerate() {
        for &v in members {
            id[v] = c;
        }
    }
    let mut dag = vec![Vec::new(); components.len()];
    for (u, targets) in adj.iter().enumerate() {
        for &v in targets {
            if id[u] != id[v] {
                dag[id[u]].push(id[v]);
            }
        }
    }
    for targets in &mut dag {
        targets.sort_unstable();
        targets.dedup();
    }
    (id, dag)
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

    #[test]
    fn condensation_collapses_cycles() {
        let adj = vec![vec![1], vec![0, 2], vec![3], vec![2]];
        let (id, dag) = condensation(&adj);
        assert_eq!(id[0], id[1]);
        assert_eq!(id[2], id[3]);
        assert_ne!(id[0], id[2]);
        let src = id[0];
        assert_eq!(dag[src], vec![id[2]]);
        assert!(dag[id[2]].is_empty());
    }

    #[test]
    fn condensation_edges_point_to_lower_ids() {
        let adj = vec![vec![1, 2], vec![2], vec![0, 3], vec![]];
        let (_, dag) = condensation(&adj);
        for (c, targets) in dag.iter().enumerate() {
            assert!(targets.iter().all(|&t| t < c));
        }
    }
}
