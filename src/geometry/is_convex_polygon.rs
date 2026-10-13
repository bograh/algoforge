//! Convexity test for simple polygons.
//!
//! A polygon is convex when every turn has the same direction and the edges
//! wind around the polygon exactly once. The check takes the sign of the cross
//! product at each vertex, rejects repeated vertices, and sums the exterior
//! angles, which must add up to one full turn (2π in absolute value). A star
//! such as a pentagram turns the same way everywhere but winds twice, so it is
//! rejected by the winding test.
//!
//! - Time: O(n)
//! - Space: O(1)
//! - Tolerance: cross products within 1e-12 count as straight

use std::f64::consts::TAU;

/// A point as `(x, y)`.
type Point = (f64, f64);

/// Turns with a cross product smaller than this are treated as straight.
const EPS: f64 = 1e-12;

/// Returns `true` if the polygon given by `points` (in order) is convex.
///
/// Collinear vertices are allowed. Polygons with fewer than three points, with
/// repeated consecutive vertices, or whose vertices are all collinear are not
/// convex.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::is_convex_polygon::is_convex_polygon;
///
/// let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
/// assert!(is_convex_polygon(&square));
///
/// let arrowhead = [(0.0, 0.0), (2.0, 1.0), (0.0, 2.0), (0.5, 1.0)];
/// assert!(!is_convex_polygon(&arrowhead));
/// ```
pub fn is_convex_polygon(points: &[Point]) -> bool {
    let n = points.len();
    if n < 3 {
        return false;
    }
    let mut positive_turn: Option<bool> = None;
    let mut total_turn = 0.0;
    for (i, &a) in points.iter().enumerate() {
        let b = points[(i + 1) % n];
        let c = points[(i + 2) % n];
        if distance(a, b) <= EPS {
            return false;
        }
        let cross = turn(a, b, c);
        if cross.abs() > EPS {
            let is_left = cross > 0.0;
            match positive_turn {
                None => positive_turn = Some(is_left),
                Some(seen) if seen != is_left => return false,
                Some(_) => {}
            }
        }
        total_turn += turn_angle(a, b, c);
    }
    positive_turn.is_some() && (total_turn.abs() - TAU).abs() < 1e-6
}

/// Cross product of the edges `a -> b` and `b -> c`. Its sign is the turn direction.
fn turn(a: Point, b: Point, c: Point) -> f64 {
    (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0)
}

/// Signed exterior angle at `b`, in radians, in `(-PI, PI]`.
fn turn_angle(a: Point, b: Point, c: Point) -> f64 {
    let (ux, uy) = (b.0 - a.0, b.1 - a.1);
    let (vx, vy) = (c.0 - b.0, c.1 - b.1);
    (ux * vy - uy * vx).atan2(ux * vx + uy * vy)
}

fn distance(a: Point, b: Point) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_is_convex_in_either_winding() {
        let ccw = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let cw = [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)];
        assert!(is_convex_polygon(&ccw));
        assert!(is_convex_polygon(&cw));
    }

    #[test]
    fn triangle_is_convex() {
        assert!(is_convex_polygon(&[(0.0, 0.0), (4.0, 0.0), (1.0, 3.0)]));
    }

    #[test]
    fn l_shape_is_concave() {
        let l = [
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ];
        assert!(!is_convex_polygon(&l));
    }

    #[test]
    fn collinear_vertices_are_allowed() {
        let with_midpoint = [(0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        assert!(is_convex_polygon(&with_midpoint));
    }

    #[test]
    fn degenerate_inputs_are_not_convex() {
        assert!(!is_convex_polygon(&[]));
        assert!(!is_convex_polygon(&[(0.0, 0.0), (1.0, 1.0)]));
        assert!(!is_convex_polygon(&[(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)]));
    }

    #[test]
    fn pentagram_winds_twice_and_is_rejected() {
        let star: Vec<Point> = [0, 2, 4, 1, 3]
            .iter()
            .map(|&k| {
                let angle = TAU * k as f64 / 5.0;
                (angle.cos(), angle.sin())
            })
            .collect();
        assert!(!is_convex_polygon(&star));
    }

    #[test]
    fn repeated_vertex_is_rejected() {
        let doubled = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        assert!(!is_convex_polygon(&doubled));
    }
}
