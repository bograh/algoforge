//! Great-circle distance between latitude/longitude points.

/// A point as `(latitude, longitude)` in degrees.
type Point = (f64, f64);

/// Returns the great-circle distance between `from` and `to` on a sphere of
/// the given `radius`.
pub fn haversine_distance(from: Point, to: Point, radius: f64) -> f64 {
    let (lat1, lon1) = (from.0.to_radians(), from.1.to_radians());
    let (lat2, lon2) = (to.0.to_radians(), to.1.to_radians());
    let d_lat = lat2 - lat1;
    let d_lon = lon2 - lon1;
    let a = (d_lat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (d_lon / 2.0).sin().powi(2);
    2.0 * radius * a.sqrt().atan2((1.0 - a).sqrt())
}
