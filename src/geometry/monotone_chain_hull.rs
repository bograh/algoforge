//! Convex hull with Andrew's monotone chain.
//!
//! Points are sorted by `x`, then `y`. Scanning left to right builds the lower
//! hull, and scanning right to left builds the upper hull. Each scan keeps a
//! stack and pops while the last turn is not strictly counter-clockwise, so
//! collinear points on an edge are dropped. The two chains share their first
//! and last points, so those are removed from one chain before the two are
//! joined into a single counter-clockwise loop.
//!
//! - Time: O(n log n), dominated by the sort; the scans are O(n)
//! - Space: O(n) for the sorted copy and the output

/// Cross product of `a - o` and `b - o`. Positive when `b` is counter-clockwise
/// from `a` as seen from `o`.
fn cross(o: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
}

/// Returns the convex hull of `points` in counter-clockwise order.
///
/// Collinear points on the hull boundary are dropped. Duplicate points are
/// removed first, so all-identical input yields a single point.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::monotone_chain_hull::convex_hull;
///
/// let points = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0), (2.0, 2.0)];
/// let hull = convex_hull(&points);
/// assert_eq!(hull.len(), 4);
/// assert!(!hull.contains(&(2.0, 2.0)));
/// ```
pub fn convex_hull(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut pts = points.to_vec();
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    // Repeated points would otherwise appear as zero-length edges.
    pts.dedup();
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Shoelace area, used to check winding direction of the hull.
    fn signed_area(poly: &[(f64, f64)]) -> f64 {
        let n = poly.len();
        let sum: f64 = (0..n)
            .map(|i| {
                let (a, b) = (poly[i], poly[(i + 1) % n]);
                a.0 * b.1 - b.0 * a.1
            })
            .sum();
        sum / 2.0
    }

    #[test]
    fn empty_and_small_inputs() {
        assert!(convex_hull(&[]).is_empty());
        assert_eq!(convex_hull(&[(1.0, 1.0)]), [(1.0, 1.0)]);
        assert_eq!(convex_hull(&[(1.0, 1.0), (0.0, 0.0)]).len(), 2);
    }

    #[test]
    fn square_with_interior_point() {
        let pts = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (1.0, 1.0)];
        let hull = convex_hull(&pts);
        assert_eq!(hull.len(), 4);
        assert!(!hull.contains(&(1.0, 1.0)));
    }

    #[test]
    fn hull_is_counter_clockwise_without_repeated_vertices() {
        let pts = [(3.0, 1.0), (0.0, 0.0), (2.0, 4.0), (5.0, 3.0), (1.0, 2.0)];
        let hull = convex_hull(&pts);
        assert!(signed_area(&hull) > 0.0);
        assert_eq!(hull.first(), Some(&(0.0, 0.0)));
        assert_eq!(hull.iter().filter(|p| p.0 == 0.0 && p.1 == 0.0).count(), 1);
    }

    #[test]
    fn collinear_midpoint_is_dropped() {
        let pts = [(0.0, 0.0), (2.0, 0.0), (4.0, 0.0), (2.0, 3.0)];
        let hull = convex_hull(&pts);
        assert_eq!(hull.len(), 3);
        assert!(!hull.contains(&(2.0, 0.0)));
    }

    #[test]
    fn every_input_point_is_inside_hull() {
        // Fixed-seed LCG so the test is deterministic.
        let mut state: u64 = 7;
        let mut next = || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) as f64 / (1u64 << 31) as f64 * 100.0
        };
        let pts: Vec<(f64, f64)> = (0..200).map(|_| (next(), next())).collect();
        let hull = convex_hull(&pts);
        for p in &pts {
            for (&a, &b) in hull.iter().zip(hull.iter().cycle().skip(1)) {
                assert!(cross(a, b, *p) >= -1e-9);
            }
        }
    }

    #[test]
    fn all_identical_points_give_single_point() {
        assert_eq!(convex_hull(&[(4.0, 4.0); 5]), [(4.0, 4.0)]);
    }

    #[test]
    fn duplicates_give_distinct_vertices() {
        let pts = [
            (0.0, 0.0),
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 0.0),
            (0.0, 3.0),
            (0.0, 3.0),
        ];
        let hull = convex_hull(&pts);
        assert_eq!(hull.len(), 3);
        assert!(signed_area(&hull) > 0.0);
    }

    #[test]
    fn many_collinear_points_give_endpoints() {
        let pts: Vec<(f64, f64)> = (0..10).map(|i| (i as f64, 2.0 * i as f64)).collect();
        let hull = convex_hull(&pts);
        assert_eq!(hull, [(0.0, 0.0), (9.0, 18.0)]);
    }
}
