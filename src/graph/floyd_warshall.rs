//! All-pairs shortest paths with the Floyd-Warshall algorithm.
//!
//! Dynamic programming over intermediate vertices: after allowing vertices
//! `0..=k` as intermediates, `dist[i][j]` holds the best distance found so far.
//! Processing one intermediate vertex `k` at a time handles every pair in a
//! single triple loop. A negative value on the diagonal reveals a negative
//! cycle.
//!
//! - Time: O(V^3)
//! - Space: O(V^2)

/// Distance matrix where `None` marks an unreachable pair.
pub type Matrix = Vec<Vec<Option<i64>>>;

/// Returns the all-pairs distance matrix for a weighted directed edge list.
///
/// `result[i][j]` is the shortest distance from `i` to `j`, or `None` when
/// `j` is unreachable. Returns `None` on an out-of-range endpoint or a
/// negative cycle.
///
/// # Examples
///
/// ```
/// use algoforge::graph::floyd_warshall::floyd_warshall;
///
/// let edges = [(0, 1, 3), (1, 2, 4), (0, 2, 10)];
/// let dist = floyd_warshall(3, &edges).unwrap();
/// assert_eq!(dist[0][2], Some(7));
/// assert_eq!(dist[2][0], None);
/// ```
pub fn floyd_warshall(n: usize, edges: &[(usize, usize, i64)]) -> Option<Matrix> {
    run(n, edges).map(|(dist, _)| dist)
}

/// Computes distances and the first hop `next[i][j]` on each shortest path.
fn run(n: usize, edges: &[(usize, usize, i64)]) -> Option<(Matrix, Vec<Vec<Option<usize>>>)> {
    if edges.iter().any(|&(u, v, _)| u >= n || v >= n) {
        return None;
    }
    let mut dist: Matrix = vec![vec![None; n]; n];
    let mut next = vec![vec![None; n]; n];
    for (i, row) in dist.iter_mut().enumerate() {
        row[i] = Some(0);
    }
    for (i, row) in next.iter_mut().enumerate() {
        row[i] = Some(i);
    }
    for &(u, v, w) in edges {
        let better = match dist[u][v] {
            None => true,
            Some(current) => w < current,
        };
        if better {
            dist[u][v] = Some(w);
            next[u][v] = Some(v);
        }
    }
    for k in 0..n {
        for i in 0..n {
            let Some(dik) = dist[i][k] else { continue };
            for j in 0..n {
                let Some(dkj) = dist[k][j] else { continue };
                let candidate = dik.saturating_add(dkj);
                let improves = match dist[i][j] {
                    None => true,
                    Some(current) => candidate < current,
                };
                if improves {
                    dist[i][j] = Some(candidate);
                    next[i][j] = next[i][k];
                }
            }
        }
    }
    if (0..n).any(|i| matches!(dist[i][i], Some(d) if d < 0)) {
        return None;
    }
    Some((dist, next))
}

/// Returns one shortest route from `from` to `to`, including both endpoints.
///
/// Uses the `next` table from the same pass that computed the distances, so
/// the route costs exactly the distance reported by [`floyd_warshall`].
///
/// # Examples
///
/// ```
/// use algoforge::graph::floyd_warshall::shortest_route;
///
/// let edges = [(0, 1, 3), (1, 2, 4), (0, 2, 10)];
/// assert_eq!(shortest_route(3, &edges, 0, 2), Some(vec![0, 1, 2]));
/// ```
pub fn shortest_route(
    n: usize,
    edges: &[(usize, usize, i64)],
    from: usize,
    to: usize,
) -> Option<Vec<usize>> {
    let (dist, next) = run(n, edges)?;
    dist.get(from)?.get(to)?.as_ref()?;
    let mut route = vec![from];
    let mut cur = from;
    while cur != to {
        cur = next[cur][to]?;
        route.push(cur);
    }
    Some(route)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_all_pairs_distances() {
        let edges = [(0, 1, 3), (1, 2, 4), (0, 2, 10)];
        let d = floyd_warshall(3, &edges).unwrap();
        assert_eq!(d[0], vec![Some(0), Some(3), Some(7)]);
        assert_eq!(d[1], vec![None, Some(0), Some(4)]);
        assert_eq!(d[2], vec![None, None, Some(0)]);
    }

    #[test]
    fn diagonal_is_zero_for_isolated_vertices() {
        let d = floyd_warshall(2, &[]).unwrap();
        assert_eq!(d, vec![vec![Some(0), None], vec![None, Some(0)]]);
    }

    #[test]
    fn handles_negative_edges() {
        let edges = [(0, 1, 4), (1, 2, -2), (0, 2, 5)];
        let d = floyd_warshall(3, &edges).unwrap();
        assert_eq!(d[0][2], Some(2));
    }

    #[test]
    fn detects_negative_cycles() {
        let edges = [(0, 1, 1), (1, 0, -2)];
        assert_eq!(floyd_warshall(2, &edges), None);
    }

    #[test]
    fn rejects_out_of_range_endpoints() {
        assert_eq!(floyd_warshall(2, &[(0, 2, 1)]), None);
    }

    #[test]
    fn route_follows_cheapest_path() {
        let edges = [(0, 1, 3), (1, 2, 4), (0, 2, 10)];
        assert_eq!(shortest_route(3, &edges, 0, 2), Some(vec![0, 1, 2]));
        assert_eq!(shortest_route(3, &edges, 2, 2), Some(vec![2]));
    }

    #[test]
    fn route_is_none_when_unreachable() {
        let edges = [(0, 1, 3)];
        assert_eq!(shortest_route(3, &edges, 1, 0), None);
        assert_eq!(shortest_route(3, &edges, 0, 9), None);
    }
}
