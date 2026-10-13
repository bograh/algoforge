//! Convex hull with Andrew's monotone chain.

/// Cross product of `a - o` and `b - o`. Positive when `b` is counter-clockwise
/// from `a` as seen from `o`.
fn cross(o: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
}

/// Returns the convex hull of `points` in counter-clockwise order.
///
/// Collinear points on the hull boundary are dropped.
pub fn convex_hull(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut pts = points.to_vec();
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    if pts.len() < 3 {
        return pts;
    }

    // Builds one chain by scanning points in the given order and popping
    // whenever the last turn is not strictly counter-clockwise.
    fn chain(points: impl Iterator<Item = (f64, f64)>) -> Vec<(f64, f64)> {
        let mut hull: Vec<(f64, f64)> = Vec::new();
        for p in points {
            while hull.len() >= 2 {
                let (a, b) = (hull[hull.len() - 2], hull[hull.len() - 1]);
                if cross(a, b, p) > 0.0 {
                    break;
                }
                hull.pop();
            }
            hull.push(p);
        }
        hull
    }

    let mut lower = chain(pts.iter().copied());
    let mut upper = chain(pts.iter().rev().copied());
    // Each chain ends at the point where the other begins, so drop both
    // copies to avoid repeating the first and last vertices.
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}
