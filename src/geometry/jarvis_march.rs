//! Convex hull with Jarvis march (gift wrapping).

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
/// Collinear points on the hull boundary are dropped.
pub fn convex_hull(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let n = points.len();
    if n < 3 {
        return points.to_vec();
    }
    // Start from the leftmost point, ties broken by the lowest y. It is always
    // on the hull.
    let Some(start) = (0..n).min_by(|&i, &j| {
        points[i]
            .0
            .total_cmp(&points[j].0)
            .then(points[i].1.total_cmp(&points[j].1))
    }) else {
        return Vec::new();
    };

    let mut hull = Vec::new();
    let mut current = start;
    loop {
        hull.push(points[current]);
        // Pick the most counter-clockwise point seen from `current`. Every point
        // must end up to the left of the chosen edge.
        let mut next = (current + 1) % n;
        for (i, &p) in points.iter().enumerate() {
            let turn = cross(points[current], points[next], p);
            let farther = dist_sq(points[current], p) > dist_sq(points[current], points[next]);
            if turn < 0.0 || (turn == 0.0 && farther) {
                next = i;
            }
        }
        current = next;
        // The guard stops the walk if degenerate input would cycle without
        // returning to the start.
        if current == start || hull.len() > n {
            break;
        }
    }
    hull
}
