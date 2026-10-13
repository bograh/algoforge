//! Rotating calipers for convex polygon diameter.

/// Finds the farthest pair of vertices of a convex polygon.
///
/// The polygon must be given in counter-clockwise order. Returns `None` when
/// fewer than two vertices are given.
pub fn convex_diameter(polygon: &[(f64, f64)]) -> Option<((f64, f64), (f64, f64))> {
    let n = polygon.len();
    if n < 2 {
        return None;
    }
    if n == 2 {
        return Some((polygon[0], polygon[1]));
    }
    let mut best = (polygon[0], polygon[1]);
    let mut best_sq = squared_distance(polygon[0], polygon[1]);
    let mut j = 1;
    for (i, &a) in polygon.iter().enumerate() {
        let b = polygon[(i + 1) % n];
        // Advance the opposite vertex while it lies farther from edge a -> b.
        while cross(a, b, polygon[(j + 1) % n]) > cross(a, b, polygon[j]) {
            j = (j + 1) % n;
        }
        let far = polygon[j];
        for (p, q) in [(a, far), (b, far)] {
            let d = squared_distance(p, q);
            if d > best_sq {
                best_sq = d;
                best = (p, q);
            }
        }
    }
    Some(best)
}

/// Twice the signed area of triangle `a, b, p`. Positive when `p` lies left of `a -> b`.
fn cross(a: (f64, f64), b: (f64, f64), p: (f64, f64)) -> f64 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}

fn squared_distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    dx * dx + dy * dy
}

#[cfg(test)]
mod tests {
    use super::*;

    fn circle_polygon(n: usize) -> Vec<(f64, f64)> {
        (0..n)
            .map(|i| {
                let angle = std::f64::consts::TAU * i as f64 / n as f64;
                (angle.cos(), angle.sin())
            })
            .collect()
    }

    fn brute_force(polygon: &[(f64, f64)]) -> f64 {
        let mut best = 0.0_f64;
        for (i, &a) in polygon.iter().enumerate() {
            for &b in &polygon[i + 1..] {
                best = best.max(squared_distance(a, b).sqrt());
            }
        }
        best
    }

    #[test]
    fn fewer_than_two_vertices_gives_none() {
        assert!(convex_diameter(&[]).is_none());
        assert!(convex_diameter(&[(1.0, 1.0)]).is_none());
    }

    #[test]
    fn two_vertices_are_their_own_diameter() {
        let (p, q) = convex_diameter(&[(0.0, 0.0), (3.0, 4.0)]).expect("two vertices");
        assert!((squared_distance(p, q).sqrt() - 5.0).abs() < 1e-9);
    }

    #[test]
    fn square_diameter_is_diagonal() {
        let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        let (p, q) = convex_diameter(&square).expect("square");
        assert!((squared_distance(p, q) - 8.0).abs() < 1e-9);
    }

    #[test]
    fn triangle_diameter_is_longest_side() {
        let tri = [(0.0, 0.0), (10.0, 0.0), (1.0, 1.0)];
        let (p, q) = convex_diameter(&tri).expect("triangle");
        assert!((squared_distance(p, q) - 100.0).abs() < 1e-9);
    }

    #[test]
    fn matches_brute_force_on_regular_polygons() {
        for n in [5, 8, 13, 37] {
            let poly = circle_polygon(n);
            let (p, q) = convex_diameter(&poly).expect("polygon");
            let fast = squared_distance(p, q).sqrt();
            assert!((fast - brute_force(&poly)).abs() < 1e-9, "n = {n}");
        }
    }

    #[test]
    fn even_regular_polygon_has_diameter_two() {
        let poly = circle_polygon(12);
        let (p, q) = convex_diameter(&poly).expect("polygon");
        assert!((squared_distance(p, q).sqrt() - 2.0).abs() < 1e-9);
    }
}
