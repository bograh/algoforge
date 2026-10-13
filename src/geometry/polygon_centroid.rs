//! Centroid of a simple polygon.

/// Returns the centroid of the area enclosed by a simple polygon.
///
/// Vertices may be listed clockwise or counter-clockwise. Returns `None` for an
/// empty input or a polygon with zero area.
pub fn polygon_centroid(points: &[(f64, f64)]) -> Option<(f64, f64)> {
    let n = points.len();
    if n == 0 {
        return None;
    }
    let mut area2 = 0.0;
    let mut cx = 0.0;
    let mut cy = 0.0;
    for (i, &(x0, y0)) in points.iter().enumerate() {
        let (x1, y1) = points[(i + 1) % n];
        let cross = x0 * y1 - x1 * y0;
        area2 += cross;
        cx += (x0 + x1) * cross;
        cy += (y0 + y1) * cross;
    }
    if area2 == 0.0 {
        return None;
    }
    let k = 3.0 * area2;
    Some((cx / k, cy / k))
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
}
