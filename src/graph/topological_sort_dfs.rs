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
