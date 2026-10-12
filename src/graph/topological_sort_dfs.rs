//! Topological sort with depth-first search.

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    Unvisited,
    OnStack,
    Done,
}

/// Returns a topological order, or `None` if the graph has a cycle.
///
/// Also returns `None` if an edge points outside the graph.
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
}
