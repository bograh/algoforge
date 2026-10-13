//! Hierholzer's Eulerian path.
//!
//! An Eulerian path uses every edge exactly once. For a directed multigraph this
//! exists when the start has one more outgoing than incoming edge, the end has one
//! more incoming than outgoing, all other vertices balance, and the edges form one
//! connected piece. Hierholzer's algorithm walks greedily until it gets stuck, which
//! can only happen at the end vertex. It then pops that vertex onto the output and
//! backtracks, splicing in closed sub-walks as it goes. The output is reversed at
//! the end.
//!
//! - Time: O(V + E)
//! - Space: O(V + E)
/// Returns a sequence of vertices that uses every directed edge of `adj` exactly
/// once, or `None` if no such walk exists.
///
/// # Examples
///
/// ```
/// use algoforge::graph::hierholzer_euler_path::euler_path;
///
/// // 0 -> 1 -> 2 -> 0 is a balanced directed cycle.
/// let adj = vec![vec![1], vec![2], vec![0]];
/// assert_eq!(euler_path(&adj), Some(vec![0, 1, 2, 0]));
/// ```
pub fn euler_path(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let n = adj.len();
    if n == 0 || adj.iter().flatten().any(|&v| v >= n) {
        return None;
    }
    let total_edges: usize = adj.iter().map(Vec::len).sum();
    let mut in_degree = vec![0i64; n];
    for &v in adj.iter().flatten() {
        in_degree[v] += 1;
    }
    // Start at the vertex with one extra outgoing edge, if there is one.
    let mut start = None;
    let mut extra_starts = 0;
    let mut extra_ends = 0;
    for u in 0..n {
        let balance = adj[u].len() as i64 - in_degree[u];
        match balance {
            0 => {}
            1 => {
                extra_starts += 1;
                start = Some(u);
            }
            -1 => extra_ends += 1,
            _ => return None,
        }
    }
    if extra_starts > 1 || extra_ends != extra_starts {
        return None;
    }
    let start = start
        .or_else(|| (0..n).find(|&u| !adj[u].is_empty()))
        .unwrap_or(0);

    // Walk greedily, and when stuck, splice the vertex into the output.
    let mut next_edge = vec![0usize; n];
    let mut stack = vec![start];
    let mut path = Vec::with_capacity(total_edges + 1);
    while let Some(&u) = stack.last() {
        if next_edge[u] < adj[u].len() {
            let v = adj[u][next_edge[u]];
            next_edge[u] += 1;
            stack.push(v);
        } else if let Some(done) = stack.pop() {
            path.push(done);
        }
    }
    path.reverse();
    // Every edge must be reached from the start.
    (path.len() == total_edges + 1).then_some(path)
}

/// Returns an Eulerian circuit (a walk that starts and ends at the same vertex), or
/// `None` if the graph has no Eulerian circuit.
///
/// # Examples
///
/// ```
/// use algoforge::graph::hierholzer_euler_path::euler_circuit;
///
/// assert!(euler_circuit(&[vec![1], vec![0]]).is_some());
/// assert!(euler_circuit(&[vec![1], vec![]]).is_none());
/// ```
pub fn euler_circuit(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let walk = euler_path(adj)?;
    (walk.first() == walk.last()).then_some(walk)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns whether `walk` uses each directed edge of `adj` exactly once and is a
    /// valid walk: consecutive vertices are joined by an unused edge.
    fn is_euler_walk(adj: &[Vec<usize>], walk: &[usize]) -> bool {
        let mut remaining: Vec<Vec<usize>> = adj.to_vec();
        for pair in walk.windows(2) {
            let Some(pos) = remaining[pair[0]].iter().position(|&v| v == pair[1]) else {
                return false;
            };
            remaining[pair[0]].swap_remove(pos);
        }
        remaining.iter().all(Vec::is_empty)
    }

    #[test]
    fn directed_cycle_is_a_circuit() {
        let adj = vec![vec![1], vec![2], vec![0]];
        let walk = euler_path(&adj).expect("balanced cycle");
        assert_eq!(walk, [0, 1, 2, 0]);
        assert!(is_euler_walk(&adj, &walk));
    }

    #[test]
    fn unbalanced_endpoints_give_a_path() {
        let adj = vec![vec![1], vec![2], vec![]];
        let walk = euler_path(&adj).expect("one start, one end");
        assert_eq!(walk, [0, 1, 2]);
    }

    #[test]
    fn parallel_edges_are_all_used() {
        let adj = vec![vec![1, 1], vec![0]];
        let walk = euler_path(&adj).expect("balanced multigraph");
        assert_eq!(walk.len(), 4);
        assert!(is_euler_walk(&adj, &walk));
    }

    #[test]
    fn impossible_inputs_return_none() {
        // Vertex 0 has two more outgoing than incoming edges.
        assert_eq!(euler_path(&[vec![1, 2], vec![], vec![]]), None);
        // Two disjoint cycles cannot be covered by one walk.
        assert_eq!(euler_path(&[vec![1], vec![0], vec![3], vec![2]]), None);
        // Edge to a vertex outside the graph.
        assert_eq!(euler_path(&[vec![5]]), None);
        assert_eq!(euler_path(&[]), None);
    }

    #[test]
    fn graph_without_edges_gives_single_vertex() {
        assert_eq!(euler_path(&[vec![], vec![]]), Some(vec![0]));
    }
    #[test]
    fn circuit_requires_the_walk_to_close() {
        assert!(euler_circuit(&[vec![1], vec![0]]).is_some());
        assert_eq!(euler_circuit(&[vec![1], vec![]]), None);
    }
}
