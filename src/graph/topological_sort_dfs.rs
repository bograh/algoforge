//! Topological sorting with depth-first search.
//!
//! Runs a DFS over every vertex and records each vertex when it finishes. The
//! reverse of finishing order is a topological order. Vertices are marked
//! `OnStack` while active, so an edge back to an active vertex reveals a cycle,
//! which is then reported with its vertices.
//!
//! - Time: O(V + E)
//! - Space: O(V)

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    Unvisited,
    OnStack,
    Done,
}

/// Returns a topological order, or `None` if the graph has a cycle.
///
/// Also returns `None` if an edge points outside the graph.
///
/// # Examples
///
/// ```
/// use algoforge::graph::topological_sort_dfs::topological_order;
///
/// let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
/// let order = topological_order(&adj).unwrap();
/// assert_eq!(order.first(), Some(&0));
/// assert_eq!(order.last(), Some(&3));
/// assert_eq!(topological_order(&[vec![1], vec![0]]), None);
/// ```
pub fn topological_order(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    dfs_order(adj).ok()
}

/// Reverse postorder DFS. On a back edge, returns the cycle found.
fn dfs_order(adj: &[Vec<usize>]) -> Result<Vec<usize>, Vec<usize>> {
    let n = adj.len();
    if adj.iter().flatten().any(|&v| v >= n) {
        return Err(Vec::new());
    }
    let mut marks = vec![Mark::Unvisited; n];
    let mut finished = Vec::with_capacity(n);
    for root in 0..n {
        if marks[root] != Mark::Unvisited {
            continue;
        }
        marks[root] = Mark::OnStack;
        let mut stack = vec![(root, 0usize)];
        while let Some((u, i)) = stack.pop() {
            if let Some(&v) = adj[u].get(i) {
                stack.push((u, i + 1));
                match marks[v] {
                    Mark::Unvisited => {
                        marks[v] = Mark::OnStack;
                        stack.push((v, 0));
                    }
                    Mark::OnStack => {
                        // Back edge: the cycle is the active path from v to u.
                        let start = stack.iter().position(|&(w, _)| w == v).unwrap_or(0);
                        return Err(stack[start..].iter().map(|&(w, _)| w).collect());
                    }
                    Mark::Done => {}
                }
            } else {
                marks[u] = Mark::Done;
                finished.push(u);
            }
        }
    }
    finished.reverse();
    Ok(finished)
}

/// Returns one directed cycle as a vertex list, or `None` if the graph is acyclic.
///
/// Useful for explaining why a dependency graph cannot be scheduled.
///
/// # Examples
///
/// ```
/// use algoforge::graph::topological_sort_dfs::find_cycle;
///
/// let adj = vec![vec![1], vec![2], vec![1]];
/// assert_eq!(find_cycle(&adj), Some(vec![1, 2]));
/// ```
pub fn find_cycle(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    dfs_order(adj).err().filter(|cycle| !cycle.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_valid_order(adj: &[Vec<usize>], order: &[usize]) -> bool {
        let mut pos = vec![0; adj.len()];
        for (i, &v) in order.iter().enumerate() {
            pos[v] = i;
        }
        order.len() == adj.len()
            && adj
                .iter()
                .enumerate()
                .all(|(u, vs)| vs.iter().all(|&v| pos[u] < pos[v]))
    }

    #[test]
    fn orders_a_dag() {
        let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
        let order = topological_order(&adj).unwrap();
        assert!(is_valid_order(&adj, &order));
    }

    #[test]
    fn rejects_cyclic_graphs() {
        assert_eq!(topological_order(&[vec![1], vec![2], vec![1]]), None);
    }

    #[test]
    fn rejects_out_of_range_edges() {
        assert_eq!(topological_order(&[vec![5]]), None);
    }

    #[test]
    fn handles_disconnected_vertices() {
        let adj = vec![vec![], vec![0], vec![], vec![2]];
        let order = topological_order(&adj).unwrap();
        assert!(is_valid_order(&adj, &order));
    }

    #[test]
    fn empty_graph_has_empty_order() {
        assert_eq!(topological_order(&[]), Some(vec![]));
    }

    #[test]
    fn find_cycle_returns_a_real_cycle() {
        // 0 -> 1 -> 2 -> 1 contains the cycle 1 -> 2 -> 1.
        let adj = vec![vec![1], vec![2], vec![1], vec![]];
        let cycle = find_cycle(&adj).unwrap();
        assert_eq!(cycle.len(), 2);
        for w in cycle.windows(2) {
            assert!(adj[w[0]].contains(&w[1]));
        }
        assert!(adj[*cycle.last().unwrap()].contains(&cycle[0]));
    }

    #[test]
    fn find_cycle_is_none_for_dags() {
        assert_eq!(find_cycle(&[vec![1], vec![]]), None);
        assert_eq!(find_cycle(&[vec![9]]), None);
    }
}
