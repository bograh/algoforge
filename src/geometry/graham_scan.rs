//! Convex hull with the Graham scan.
//!
//! The hull is the smallest convex polygon containing all input points. The
//! scan picks the lowest point (ties broken by smallest x) as a pivot, which is
//! guaranteed to be on the hull. The remaining points are sorted by polar angle
//! around the pivot, with ties broken by distance. Then a stack walks that
//! order: each new point pops the top of the stack while the last two stack
//! entries and the new point do not make a strict left turn. Popping on a zero
//! cross product also removes collinear points on hull edges.
//!
//! - Time: O(n log n), dominated by the angular sort
//! - Space: O(n) for the sorted copy and the output
//! - Output: hull vertices in counter-clockwise order, starting at the pivot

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
/// Collinear points on the hull boundary are dropped. Duplicate points are
/// removed first, so all-identical input yields a single point. Empty input
/// gives an empty vector.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::graham_scan::convex_hull;
///
/// let points = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0), (2.0, 2.0)];
/// let hull = convex_hull(&points);
/// assert_eq!(hull.len(), 4);
/// assert!(!hull.contains(&(2.0, 2.0)));
/// ```
pub fn convex_hull(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut pts = points.to_vec();
    // Duplicates would confuse the angular sort and the pivot removal.
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    pts.dedup();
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
    fn empty_input_gives_empty_hull() {
        assert!(convex_hull(&[]).is_empty());
    }

    #[test]
    fn interior_points_are_removed() {
        let pts = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (1.0, 1.0)];
        let hull = convex_hull(&pts);
        assert_eq!(hull.len(), 4);
        assert!(!hull.contains(&(1.0, 1.0)));
    }

    #[test]
    fn hull_is_counter_clockwise() {
        let pts = [(3.0, 1.0), (0.0, 0.0), (2.0, 4.0), (5.0, 3.0), (1.0, 2.0)];
        let hull = convex_hull(&pts);
        assert!(signed_area(&hull) > 0.0);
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
        let mut state: u64 = 42;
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
        let pts = [(2.5, -1.0); 6];
        assert_eq!(convex_hull(&pts), [(2.5, -1.0)]);
    }

    #[test]
    fn duplicates_do_not_appear_twice() {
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
    fn single_point_and_pair() {
        assert_eq!(convex_hull(&[(1.0, 2.0)]), [(1.0, 2.0)]);
        let pair = convex_hull(&[(0.0, 0.0), (1.0, 1.0), (0.0, 0.0)]);
        assert_eq!(pair.len(), 2);
    }
}
