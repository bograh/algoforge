//! Cycle detection in directed graphs.
//!
//! A directed graph has a cycle exactly when a depth-first search finds a back
//! edge: an edge to a vertex still on the current DFS path. Vertices are coloured
//! white (unseen), grey (on the path) and black (finished). An edge into a grey
//! vertex closes a cycle. The search is iterative, so deep graphs are safe.
//!
//! - Time: O(V + E)
//! - Space: O(V)

/// Vertex colouring used by the depth-first search.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Colour {
    White,
    Grey,
    Black,
}

/// Returns `Some(true)` if the directed graph contains a cycle, `Some(false)`
/// if it is acyclic, and `None` if an edge points outside the graph.
///
/// # Examples
///
/// ```
/// use algoforge::graph::directed_cycle_detection::has_directed_cycle;
///
/// assert_eq!(has_directed_cycle(&[vec![1], vec![2], vec![0]]), Some(true));
/// assert_eq!(has_directed_cycle(&[vec![1], vec![]]), Some(false));
/// assert_eq!(has_directed_cycle(&[vec![5]]), None);
/// ```
pub fn has_directed_cycle(adj: &[Vec<usize>]) -> Option<bool> {
    search(adj).map(|result| result.is_err())
}

/// Depth-first search with three colours. Returns `Err(cycle)` on a back edge,
/// where `cycle` lists the vertices of the cycle in order.
///
/// Returns `None` for out-of-range edges.
fn search(adj: &[Vec<usize>]) -> Option<Result<(), Vec<usize>>> {
    let n = adj.len();
    if adj.iter().flatten().any(|&v| v >= n) {
        return None;
    }
    let mut colour = vec![Colour::White; n];
    for root in 0..n {
        if colour[root] != Colour::White {
            continue;
        }
        colour[root] = Colour::Grey;
        let mut stack = vec![(root, 0usize)];
        while let Some((u, i)) = stack.pop() {
            if let Some(&v) = adj[u].get(i) {
                stack.push((u, i + 1));
                match colour[v] {
                    Colour::White => {
                        colour[v] = Colour::Grey;
                        stack.push((v, 0));
                    }
                    Colour::Grey => {
                        let start = stack.iter().position(|&(w, _)| w == v).unwrap_or(0);
                        return Some(Err(stack[start..].iter().map(|&(w, _)| w).collect()));
                    }
                    Colour::Black => {}
                }
            } else {
                colour[u] = Colour::Black;
            }
        }
    }
    Some(Ok(()))
}

/// Returns one directed cycle as a vertex list, starting at a cycle vertex, or
/// `None` if there is no cycle or an edge is out of range.
///
/// For `[1, 2, 3]` the cycle is `1 -> 2 -> 3 -> 1`.
///
/// # Examples
///
/// ```
/// use algoforge::graph::directed_cycle_detection::find_directed_cycle;
///
/// let adj = vec![vec![1], vec![2], vec![1]];
/// assert_eq!(find_directed_cycle(&adj), Some(vec![1, 2]));
/// ```
pub fn find_directed_cycle(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    search(adj)?.err()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_a_three_cycle() {
        assert_eq!(has_directed_cycle(&[vec![1], vec![2], vec![0]]), Some(true));
    }

    #[test]
    fn dag_is_acyclic() {
        assert_eq!(
            has_directed_cycle(&[vec![1, 2], vec![3], vec![3], vec![]]),
            Some(false)
        );
    }

    #[test]
    fn self_loop_is_a_cycle() {
        assert_eq!(has_directed_cycle(&[vec![1], vec![1]]), Some(true));
    }

    #[test]
    fn cycle_behind_a_tree_is_found() {
        // 0 -> 1 is acyclic, but 2 -> 3 -> 2 is not.
        let adj = vec![vec![1], vec![], vec![3], vec![2]];
        assert_eq!(has_directed_cycle(&adj), Some(true));
    }

    #[test]
    fn edgeless_and_empty_graphs() {
        assert_eq!(has_directed_cycle(&[]), Some(false));
        assert_eq!(has_directed_cycle(&[vec![], vec![]]), Some(false));
    }

    #[test]
    fn invalid_edge_returns_none() {
        assert_eq!(has_directed_cycle(&[vec![2]]), None);
    }

    #[test]
    fn found_cycle_follows_real_edges() {
        let adj = vec![vec![1], vec![2], vec![0, 3], vec![]];
        let cycle = find_directed_cycle(&adj).unwrap();
        for w in cycle.windows(2) {
            assert!(adj[w[0]].contains(&w[1]));
        }
        assert!(adj[*cycle.last().unwrap()].contains(&cycle[0]));
    }

    #[test]
    fn no_cycle_reports_none() {
        assert_eq!(find_directed_cycle(&[vec![1], vec![]]), None);
    }
}
