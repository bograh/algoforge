//! Centroid of a simple polygon, and the mean of a point set.
//!
//! The area centroid is computed with the shoelace formula. Each edge
//! `p -> q` contributes a triangle with the origin whose signed area is
//! `cross(p, q)`. Summing those weighted by the edge midpoints, then dividing
//! by six times the area, gives the centroid. The sign of the total cancels
//! out, so either winding order works.
//!
//! - Time: O(n) in the number of vertices
//! - Space: O(1)

/// Relative tolerance below which the signed area counts as zero.
const AREA_EPS: f64 = 1e-12;

/// Returns the centroid of the area enclosed by a simple polygon.
///
/// Vertices may be listed clockwise or counter-clockwise. Returns `None` for an
/// empty input or a polygon whose area is zero, including one whose vertices
/// are collinear up to rounding error.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::polygon_centroid::polygon_centroid;
///
/// let square = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)];
/// let (x, y) = polygon_centroid(&square).unwrap();
/// assert!((x - 2.0).abs() < 1e-9);
/// assert!((y - 1.0).abs() < 1e-9);
/// ```
/// are collinear up to rounding error.
pub fn polygon_centroid(points: &[(f64, f64)]) -> Option<(f64, f64)> {
    let n = points.len();
    if n == 0 {
        return None;
    }
    let mut area2 = 0.0;
    let mut cx = 0.0;
    let mut cy = 0.0;
    let mut magnitude = 0.0;
    for (i, &(x0, y0)) in points.iter().enumerate() {
        let (x1, y1) = points[(i + 1) % n];
        let cross = x0 * y1 - x1 * y0;
        area2 += cross;
        magnitude += cross.abs();
        cx += (x0 + x1) * cross;
        cy += (y0 + y1) * cross;
    }
    // The signed area can cancel to a tiny residue, so compare against the
    // sum of absolute contributions rather than against zero.
    if area2.abs() <= AREA_EPS * magnitude {
        return None;
    }
    let k = 3.0 * area2;
    Some((cx / k, cy / k))
}

/// Returns the arithmetic mean of a point set, or `None` when it is empty.
///
/// This is the centroid of the points themselves, not of the polygon they
/// bound.
pub fn point_set_centroid(points: &[(f64, f64)]) -> Option<(f64, f64)> {
    if points.is_empty() {
        return None;
    }
    let n = points.len() as f64;
    let (sx, sy) = points
        .iter()
        .fold((0.0, 0.0), |(ax, ay), &(x, y)| (ax + x, ay + y));
    Some((sx / n, sy / n))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_point(p: (f64, f64), x: f64, y: f64) {
        assert!((p.0 - x).abs() < 1e-9, "x: {} != {x}", p.0);
        assert!((p.1 - y).abs() < 1e-9, "y: {} != {y}", p.1);
    }

    #[test]
    fn empty_and_degenerate_polygons_give_none() {
        assert!(polygon_centroid(&[]).is_none());
        assert!(polygon_centroid(&[(0.0, 0.0), (1.0, 1.0)]).is_none());
        assert!(polygon_centroid(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)]).is_none());
    }

    #[test]
    fn square_centroid_is_center() {
        let p =
            polygon_centroid(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).expect("square");
        assert_point(p, 1.0, 1.0);
    }

    #[test]
    fn triangle_centroid_is_vertex_mean() {
        let p = polygon_centroid(&[(0.0, 0.0), (4.0, 0.0), (0.0, 3.0)]).expect("triangle");
        assert_point(p, 4.0 / 3.0, 1.0);
    }

    #[test]
    fn winding_order_does_not_change_centroid() {
        let ccw = [(0.0, 0.0), (4.0, 0.0), (0.0, 3.0)];
        let cw = [(0.0, 0.0), (0.0, 3.0), (4.0, 0.0)];
        let a = polygon_centroid(&ccw).expect("ccw");
        let b = polygon_centroid(&cw).expect("cw");
        assert_point(a, b.0, b.1);
    }

    #[test]
    fn l_shape_centroid() {
        let l = [
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ];
        let p = polygon_centroid(&l).expect("L shape");
        assert_point(p, 5.0 / 6.0, 5.0 / 6.0);
    }

    #[test]
    fn rounding_collinear_polygon_gives_none() {
        let pts = [(0.1, 0.3), (0.7, 0.9), (1.3, 1.5)];
        assert!(polygon_centroid(&pts).is_none());
    }

    #[test]
    fn point_set_mean() {
        let p = point_set_centroid(&[(0.0, 0.0), (4.0, 0.0), (2.0, 6.0)]).expect("points");
        assert_point(p, 2.0, 2.0);
        assert!(point_set_centroid(&[]).is_none());
    }
}
