//! Perimeter of a closed polygon.
//!
//! The perimeter is the sum of the lengths of the edges `v[i] -> v[i + 1]`,
//! where the index wraps so the last vertex connects back to the first. The
//! edges are produced by `polygon_edges`, an iterator, so callers can also
//! inspect each edge without building a vector. Each edge length is computed
//! with `hypot`, which avoids overflow in the squared terms.
//!
//! - Time: O(n) in the number of vertices
//! - Space: O(1), since the edge iterator borrows the input

/// Returns an iterator over the closed polygon's edges as `(from, to)` pairs.
///
/// The last edge runs from the final vertex back to the first. A polygon with
/// `n` vertices yields `n` edges, and an empty input yields none.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::polygon_perimeter::polygon_edges;
///
/// let tri = [(0.0, 0.0), (3.0, 0.0), (0.0, 4.0)];
/// let lengths: Vec<f64> = polygon_edges(&tri)
///     .map(|(p, q)| (q.0 - p.0).hypot(q.1 - p.1))
///     .collect();
/// assert_eq!(lengths.len(), 3);
/// assert!((lengths[1] - 5.0).abs() < 1e-9);
/// ```
pub fn polygon_edges(points: &[(f64, f64)]) -> impl Iterator<Item = ((f64, f64), (f64, f64))> + '_ {
    let n = points.len();
    (0..n).map(move |i| (points[i], points[(i + 1) % n]))
}

/// Returns the total length of the closed polygon through `points`.
///
/// The last vertex is joined back to the first. Fewer than two vertices give `0.0`.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::polygon_perimeter::polygon_perimeter;
///
/// let rect = [(0.0, 0.0), (3.0, 0.0), (3.0, 4.0), (0.0, 4.0)];
/// assert!((polygon_perimeter(&rect) - 14.0).abs() < 1e-9);
/// ```
pub fn polygon_perimeter(points: &[(f64, f64)]) -> f64 {
    if points.len() < 2 {
        return 0.0;
    }
    polygon_edges(points)
        .map(|(p, q)| (q.0 - p.0).hypot(q.1 - p.1))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }

    #[test]
    fn fewer_than_two_vertices_is_zero() {
        assert_close(polygon_perimeter(&[]), 0.0);
        assert_close(polygon_perimeter(&[(5.0, 5.0)]), 0.0);
    }

    #[test]
    fn two_vertices_count_the_edge_both_ways() {
        assert_close(polygon_perimeter(&[(0.0, 0.0), (3.0, 4.0)]), 10.0);
    }

    #[test]
    fn triangle_perimeter() {
        assert_close(
            polygon_perimeter(&[(0.0, 0.0), (3.0, 0.0), (0.0, 4.0)]),
            12.0,
        );
    }

    #[test]
    fn square_perimeter() {
        let p = polygon_perimeter(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]);
        assert_close(p, 8.0);
    }

    #[test]
    fn regular_hexagon_perimeter() {
        let hex: Vec<(f64, f64)> = (0..6)
            .map(|i| {
                let angle = std::f64::consts::TAU * i as f64 / 6.0;
                (angle.cos(), angle.sin())
            })
            .collect();
        assert_close(polygon_perimeter(&hex), 6.0);
    }

    #[test]
    fn edges_wrap_around_to_first_vertex() {
        let tri = [(0.0, 0.0), (3.0, 0.0), (0.0, 4.0)];
        let edges: Vec<_> = polygon_edges(&tri).collect();
        assert_eq!(edges.len(), 3);
        assert!(edges[2].1 .0 == 0.0 && edges[2].1 .1 == 0.0);
    }

    #[test]
    fn empty_and_single_vertex_edge_counts() {
        assert_eq!(polygon_edges(&[]).count(), 0);
        assert_eq!(polygon_edges(&[(1.0, 1.0)]).count(), 1);
    }

    #[test]
    fn repeated_closing_vertex_adds_zero_length_edge() {
        let closed = [(0.0, 0.0), (3.0, 0.0), (3.0, 4.0), (0.0, 0.0)];
        assert_close(polygon_perimeter(&closed), 12.0);
        assert_eq!(polygon_edges(&closed).count(), 4);
    }
}
