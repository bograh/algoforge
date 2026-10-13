//! Closest pair of points.
//!
//! Points are sorted by x and split in half. Each half is solved recursively,
//! and the best distance `d` found so far limits the strip around the dividing
//! line that must still be checked. Inside that strip, points are ordered by y,
//! so each one is compared with only a few neighbours before the scan stops.
//!
//! - Time: O(n log n) overall; the initial sort dominates and every level of
//!   the recursion does linear work
//! - Space: O(n) for the sorted copy and the strip buffer

/// Finds the two closest points in a set using divide and conquer.
///
/// Returns `None` when fewer than two points are given.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::closest_pair::closest_pair;
///
/// let points = [(0.0, 0.0), (5.0, 5.0), (1.0, 1.0), (9.0, 0.0)];
/// let (p, q) = closest_pair(&points).unwrap();
/// let d = (p.0 - q.0).hypot(p.1 - q.1);
/// assert!((d - 2.0_f64.sqrt()).abs() < 1e-9);
/// ```
pub fn closest_pair(points: &[(f64, f64)]) -> Option<((f64, f64), (f64, f64))> {
    if points.len() < 2 {
        return None;
    }
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let (_, p, q) = solve(&mut sorted);
    Some((p, q))
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Solves a slice holding at least two points that is sorted by x on entry.
/// On return the slice is sorted by y.
fn solve(points: &mut [(f64, f64)]) -> (f64, (f64, f64), (f64, f64)) {
    let n = points.len();
    if n <= 3 {
        let mut best = (f64::INFINITY, points[0], points[1]);
        for (i, &p) in points.iter().enumerate() {
            for &q in &points[i + 1..] {
                let d = distance(p, q);
                if d < best.0 {
                    best = (d, p, q);
                }
            }
        }
        points.sort_by(|a, b| a.1.total_cmp(&b.1));
        return best;
    }
    let mid = n / 2;
    let mid_x = points[mid].0;
    let (left, right) = points.split_at_mut(mid);
    let from_left = solve(left);
    let from_right = solve(right);
    let mut best = if from_left.0 <= from_right.0 {
        from_left
    } else {
        from_right
    };
    // Both halves are now sorted by y, so this stable sort merges two runs.
    points.sort_by(|a, b| a.1.total_cmp(&b.1));
    let strip: Vec<(f64, f64)> = points
        .iter()
        .copied()
        .filter(|p| (p.0 - mid_x).abs() < best.0)
        .collect();
    for (i, &p) in strip.iter().enumerate() {
        for &q in &strip[i + 1..] {
            if q.1 - p.1 >= best.0 {
                break;
            }
            let d = distance(p, q);
            if d < best.0 {
                best = (d, p, q);
            }
        }
    }
    best
}

/// Returns the distance between the closest pair of points.
///
/// Returns `None` when fewer than two points are given.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::closest_pair::closest_pair_distance;
///
/// let points = [(0.0, 0.0), (5.0, 5.0), (1.0, 1.0), (9.0, 0.0)];
/// let d = closest_pair_distance(&points).unwrap();
/// assert!((d - 2.0_f64.sqrt()).abs() < 1e-9);
/// ```
pub fn closest_pair_distance(points: &[(f64, f64)]) -> Option<f64> {
    closest_pair(points).map(|(p, q)| distance(p, q))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg_points(n: usize, seed: u64) -> Vec<(f64, f64)> {
        let mut state = seed;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        (0..n).map(|_| (next() * 100.0, next() * 100.0)).collect()
    }

    fn brute_force(points: &[(f64, f64)]) -> f64 {
        let mut best = f64::INFINITY;
        for (i, &a) in points.iter().enumerate() {
            for &b in &points[i + 1..] {
                best = best.min(distance(a, b));
            }
        }
        best
    }

    #[test]
    fn fewer_than_two_points_gives_none() {
        assert!(closest_pair(&[]).is_none());
        assert!(closest_pair(&[(1.0, 2.0)]).is_none());
    }

    #[test]
    fn two_points_are_returned_as_is() {
        let (p, q) = closest_pair(&[(0.0, 0.0), (3.0, 4.0)]).expect("two points");
        assert!((distance(p, q) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn finds_obvious_pair() {
        let pts = [
            (0.0, 0.0),
            (10.0, 10.0),
            (3.0, 4.0),
            (10.0, 0.0),
            (3.5, 4.0),
        ];
        let (p, q) = closest_pair(&pts).expect("five points");
        assert!((distance(p, q) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn collinear_and_duplicate_points() {
        let (p, q) =
            closest_pair(&[(0.0, 0.0), (1.0, 0.0), (3.0, 0.0), (7.0, 0.0)]).expect("four points");
        assert!((distance(p, q) - 1.0).abs() < 1e-9);
        let (p, q) = closest_pair(&[(1.0, 1.0), (5.0, 5.0), (1.0, 1.0)]).expect("three points");
        assert!(distance(p, q).abs() < 1e-9);
    }

    #[test]
    fn matches_brute_force_on_pseudo_random_points() {
        for seed in 1..=3 {
            let pts = lcg_points(300, seed);
            let (p, q) = closest_pair(&pts).expect("300 points");
            assert!(
                (distance(p, q) - brute_force(&pts)).abs() < 1e-9,
                "seed {seed}"
            );
        }
    }

    #[test]
    fn distance_helper_matches_pair() {
        let pts = lcg_points(50, 9);
        let (p, q) = closest_pair(&pts).expect("50 points");
        let d = closest_pair_distance(&pts).expect("50 points");
        assert!((d - distance(p, q)).abs() < 1e-12);
        assert!(closest_pair_distance(&pts[..1]).is_none());
    }
}
