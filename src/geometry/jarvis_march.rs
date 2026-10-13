//! Convex hull with Jarvis march (gift wrapping).
//!
//! Starting from the leftmost point, which is always on the hull, the march
//! repeatedly chooses the next hull vertex. From the current vertex it looks for
//! the candidate such that every other point lies to its left, which is the most
//! counter-clockwise turn. Points collinear with the current edge are resolved
//! in favour of the farthest one, so intermediate edge points are skipped. The
//! walk ends when it returns to the start.
//!
//! The running time depends on the output size `h` (the number of hull
//! vertices), which is why this is called output-sensitive. Each step scans all
//! `n` points, giving O(nh) overall. That beats O(n log n) when the hull is
//! small, and loses to it when most points end up on the hull.
//!
//! - Time: O(nh), where `h` is the number of hull vertices
//! - Space: O(n) for the sorted copy, plus O(h) for the output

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
/// removed first, so all-identical input yields a single point.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::jarvis_march::convex_hull;
///
/// let points = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0), (2.0, 2.0)];
/// let hull = convex_hull(&points);
/// assert_eq!(hull.len(), 4);
/// assert!(!hull.contains(&(2.0, 2.0)));
/// ```
pub fn convex_hull(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut pts = points.to_vec();
    // Duplicates would make the walk stall on zero-length edges.
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    pts.dedup();
    let points = pts.as_slice();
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
    }

    #[test]
    fn square_with_interior_point() {
        let pts = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (1.0, 1.0)];
        let hull = convex_hull(&pts);
        assert_eq!(hull.len(), 4);
        assert!(!hull.contains(&(1.0, 1.0)));
    }

    #[test]
    fn starts_at_leftmost_and_is_counter_clockwise() {
        let pts = [(3.0, 1.0), (0.0, 0.0), (2.0, 4.0), (5.0, 3.0), (1.0, 2.0)];
        let hull = convex_hull(&pts);
        assert_eq!(hull.first(), Some(&(0.0, 0.0)));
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
        let mut state: u64 = 11;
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
        assert_eq!(convex_hull(&pts), [(0.0, 0.0), (9.0, 18.0)]);
    }
}
