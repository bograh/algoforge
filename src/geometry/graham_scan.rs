//! Convex hull with the Graham scan.

use std::cmp::Ordering;

/// Cross product of `a - o` and `b - o`. Positive when `b` is counter-clockwise
/// from `a` as seen from `o`.
fn cross(o: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
}

/// Squared distance between two points.
fn dist_sq(a: (f64, f64), b: (f64, f64)) -> f64 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    dx * dx + dy * dy
}

/// Returns the convex hull of `points` in counter-clockwise order.
///
/// Collinear points on the hull boundary are dropped. Empty input gives an
/// empty vector.
pub fn convex_hull(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut pts = points.to_vec();
    // The pivot is the lowest point, ties broken by the smallest x.
    let Some(pivot_idx) = (0..pts.len()).min_by(|&i, &j| {
        pts[i]
            .1
            .total_cmp(&pts[j].1)
            .then(pts[i].0.total_cmp(&pts[j].0))
    }) else {
        return Vec::new();
    };
    let pivot = pts.swap_remove(pivot_idx);

    // Every remaining point lies in the upper half-plane relative to the
    // pivot, so comparing by cross product gives a valid polar-angle order.
    pts.sort_by(|&a, &b| {
        let turn = cross(pivot, a, b);
        if turn > 0.0 {
            Ordering::Less
        } else if turn < 0.0 {
            Ordering::Greater
        } else {
            dist_sq(pivot, a).total_cmp(&dist_sq(pivot, b))
        }
    });

    let mut hull = vec![pivot];
    for p in pts {
        while hull.len() >= 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
            hull.pop();
        }
        hull.push(p);
    }
    hull
}
