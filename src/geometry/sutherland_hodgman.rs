//! Sutherland-Hodgman clipping of a polygon against a convex polygon.

/// A point as `(x, y)`.
type Point = (f64, f64);

/// Points this close to a clip edge count as inside.
const EPS: f64 = 1e-12;

/// Clips `subject` to the convex polygon `clip` and returns the result.
///
/// `clip` must be convex and listed counter-clockwise.
pub fn clip_polygon(subject: &[Point], clip: &[Point]) -> Vec<Point> {
    let mut output = subject.to_vec();
    for (i, &a) in clip.iter().enumerate() {
        let b = clip[(i + 1) % clip.len()];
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
