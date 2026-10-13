//! Great-circle distance between latitude/longitude points.
//!
//! The haversine formula gives the central angle between two points on a sphere
//! from the half-angle chord `a`, which is well conditioned for both short and
//! long distances. The distance is `2 R atan2(sqrt(a), sqrt(1 - a))`. The term
//! `a` is clamped to `[0, 1]` so antipodal points do not produce NaN.
//!
//! - Time: O(1)
//! - Space: O(1)
//! - Inputs are `(latitude, longitude)` in degrees; the result uses the units of
//!   `radius`

/// A point as `(latitude, longitude)` in degrees.
type Point = (f64, f64);

/// Returns the great-circle distance between `from` and `to` on a sphere of
/// the given `radius`.
///
/// Rounding can push the intermediate term slightly above 1 for antipodal
/// points, so it is clamped to `[0, 1]` to keep the result finite.
///
/// # Examples
///
/// ```
/// use algoforge::geometry::haversine::haversine_distance;
///
/// // One degree of longitude on the equator, on a sphere of radius 6371 km.
/// let d = haversine_distance((0.0, 0.0), (0.0, 1.0), 6371.0);
/// assert!((d - 111.195).abs() < 1e-3);
/// ```
pub fn haversine_distance(from: Point, to: Point, radius: f64) -> f64 {
    let (lat1, lon1) = (from.0.to_radians(), from.1.to_radians());
    let (lat2, lon2) = (to.0.to_radians(), to.1.to_radians());
    let d_lat = lat2 - lat1;
    let d_lon = lon2 - lon1;
    let a = (d_lat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (d_lon / 2.0).sin().powi(2);
    let a = a.clamp(0.0, 1.0);
    2.0 * radius * a.sqrt().atan2((1.0 - a).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EARTH_RADIUS_KM: f64 = 6371.0;

    #[test]
    fn same_point_is_zero() {
        let d = haversine_distance((51.5, -0.12), (51.5, -0.12), EARTH_RADIUS_KM);
        assert!(d.abs() < 1e-9);
    }

    #[test]
    fn one_degree_of_longitude_on_equator() {
        // 2 * pi * R / 360
        let d = haversine_distance((0.0, 0.0), (0.0, 1.0), EARTH_RADIUS_KM);
        assert!((d - 111.195).abs() < 1e-3);
    }

    #[test]
    fn london_to_paris() {
        let london = (51.5074, -0.1278);
        let paris = (48.8566, 2.3522);
        let d = haversine_distance(london, paris, EARTH_RADIUS_KM);
        assert!((d - 343.5).abs() < 0.5);
    }

    #[test]
    fn distance_is_symmetric() {
        let a = (10.0, 20.0);
        let b = (-33.9, 151.2);
        let ab = haversine_distance(a, b, EARTH_RADIUS_KM);
        let ba = haversine_distance(b, a, EARTH_RADIUS_KM);
        assert!((ab - ba).abs() < 1e-9);
    }

    #[test]
    fn pole_to_pole_is_half_circumference() {
        let d = haversine_distance((90.0, 0.0), (-90.0, 0.0), EARTH_RADIUS_KM);
        assert!((d - std::f64::consts::PI * EARTH_RADIUS_KM).abs() < 1e-6);
    }

    #[test]
    fn antipodal_points_stay_finite() {
        let half_circle = std::f64::consts::PI * EARTH_RADIUS_KM;
        for i in -8..=8 {
            for j in -8..=8 {
                let lat = f64::from(i) * 9.7;
                let lon = f64::from(j) * 11.3;
                let d = haversine_distance((lat, lon), (-lat, lon + 180.0), EARTH_RADIUS_KM);
                assert!(d.is_finite());
                assert!((d - half_circle).abs() < 1e-3);
            }
        }
    }
}
