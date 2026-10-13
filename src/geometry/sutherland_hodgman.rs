//! Sutherland-Hodgman clipping of a polygon against a convex polygon.
//!
//! The subject polygon is clipped one clip edge at a time. For each edge, every
//! subject edge `prev -> cur` contributes the output points that lie on the
//! inside half-plane: the crossing point when the edge enters or leaves the
//! half-plane, and `cur` when it is inside. Clipping against a convex region
//! keeps the result a single polygon, though it may contain degenerate edges
//! along the clip boundary.
//!
//! - Time: O(n * m) for a subject of n vertices and a clip of m vertices
//! - Space: O(n + m) for the intermediate polygons
//! - The clip polygon must be convex; either winding order is accepted

/// A point as `(x, y)`.
type Point = (f64, f64);

/// Points this close to a clip edge count as inside.
const EPS: f64 = 1e-12;

/// Clips `subject` to the convex polygon `clip` and returns the result.
///
/// `clip` must be convex. Either winding is accepted. A clip with fewer than
/// three vertices clips everything away.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::sutherland_hodgman::clip_polygon;
///
/// let subject = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
/// let clip = [(1.0, 1.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)];
/// let clipped = clip_polygon(&subject, &clip);
/// assert_eq!(clipped.len(), 4);
/// ```
pub fn clip_polygon(subject: &[Point], clip: &[Point]) -> Vec<Point> {
    if clip.len() < 3 {
        return Vec::new();
    }
    let mut edges = clip.to_vec();
    if signed_area(&edges) < 0.0 {
        edges.reverse();
    }
    let mut output = subject.to_vec();
    for (i, &a) in edges.iter().enumerate() {
        let b = edges[(i + 1) % edges.len()];
        let input = std::mem::take(&mut output);
        let n = input.len();
        for (j, &cur) in input.iter().enumerate() {
            let prev = input[(j + n - 1) % n];
            let cur_inside = inside(a, b, cur);
            let prev_inside = inside(a, b, prev);
            if cur_inside {
                if !prev_inside {
                    output.push(intersect(prev, cur, a, b));
                }
                output.push(cur);
            } else if prev_inside {
                output.push(intersect(prev, cur, a, b));
            }
        }
    }
    output
}

/// Signed area by the shoelace formula; positive for counter-clockwise order.
fn signed_area(polygon: &[Point]) -> f64 {
    let n = polygon.len();
    let twice: f64 = (0..n)
        .map(|i| {
            let (x0, y0) = polygon[i];
            let (x1, y1) = polygon[(i + 1) % n];
            x0 * y1 - x1 * y0
        })
        .sum();
    twice / 2.0
}

/// Signed distance-like value: positive to the left of the directed edge `a -> b`.
fn side(a: Point, b: Point, p: Point) -> f64 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}

fn inside(a: Point, b: Point, p: Point) -> bool {
    side(a, b, p) >= -EPS
}

/// Point where segment `s -> e` crosses the line through `a -> b`.
///
/// Only called when `s` and `e` lie on opposite sides, so the denominator is
/// never zero.
fn intersect(s: Point, e: Point, a: Point, b: Point) -> Point {
    let ss = side(a, b, s);
    let se = side(a, b, e);
    let t = ss / (ss - se);
    (s.0 + (e.0 - s.0) * t, s.1 + (e.1 - s.1) * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: [Point; 4] = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];

    #[test]
    fn overlapping_squares_share_a_unit_square() {
        let clip = [(1.0, 1.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)];
        let result = clip_polygon(&SQUARE, &clip);
        assert!((signed_area(&result).abs() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn subject_inside_clip_is_unchanged() {
        let clip = [(-1.0, -1.0), (3.0, -1.0), (3.0, 3.0), (-1.0, 3.0)];
        let result = clip_polygon(&SQUARE, &clip);
        assert!((signed_area(&result).abs() - 4.0).abs() < 1e-9);
    }

    #[test]
    fn disjoint_subject_clips_to_nothing() {
        let clip = [(10.0, 10.0), (11.0, 10.0), (11.0, 11.0), (10.0, 11.0)];
        assert!(clip_polygon(&SQUARE, &clip).is_empty());
    }

    #[test]
    fn triangle_clip_cuts_the_square() {
        let triangle = [(0.0, 0.0), (2.0, 0.0), (0.0, 2.0)];
        let result = clip_polygon(&SQUARE, &triangle);
        assert!((signed_area(&result).abs() - 2.0).abs() < 1e-9);
    }

    #[test]
    fn clockwise_clip_gives_the_same_result() {
        let ccw = [(1.0, 1.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)];
        let cw = [(1.0, 1.0), (1.0, 3.0), (3.0, 3.0), (3.0, 1.0)];
        let from_ccw = clip_polygon(&SQUARE, &ccw);
        let from_cw = clip_polygon(&SQUARE, &cw);
        assert!((signed_area(&from_ccw).abs() - signed_area(&from_cw).abs()).abs() < 1e-9);
        assert!((signed_area(&from_cw).abs() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn degenerate_clip_removes_everything() {
        assert!(clip_polygon(&SQUARE, &[(0.0, 0.0), (1.0, 1.0)]).is_empty());
    }
}
