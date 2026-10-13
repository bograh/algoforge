//! Perimeter of a closed polygon.

/// Returns the total length of the closed polygon through `points`.
///
/// The last vertex is joined back to the first. Fewer than two vertices give `0.0`.
pub fn polygon_perimeter(points: &[(f64, f64)]) -> f64 {
    let n = points.len();
    if n < 2 {
        return 0.0;
    }
    let mut total = 0.0;
    for (i, &p) in points.iter().enumerate() {
        let q = points[(i + 1) % n];
        total += (q.0 - p.0).hypot(q.1 - p.1);
    }
    total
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
}
