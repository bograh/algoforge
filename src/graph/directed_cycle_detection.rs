//! Cycle detection in directed graphs.

/// Vertex colouring used by the depth-first search.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Colour {
    White,
    Grey,
    Black,
}

/// Returns `Some(true)` if the directed graph contains a cycle, `Some(false)`
/// if it is acyclic, and `None` if an edge points outside the graph.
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
