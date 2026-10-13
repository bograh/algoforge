use algoforge::geometry::haversine::haversine_distance;

const EARTH_RADIUS_KM: f64 = 6371.0;

fn main() {
    let london = (51.5074, -0.1278);
    let paris = (48.8566, 2.3522);
    let km = haversine_distance(london, paris, EARTH_RADIUS_KM);
    println!("London to Paris: {km:.1} km");

    let pole_to_pole = haversine_distance((90.0, 0.0), (-90.0, 0.0), EARTH_RADIUS_KM);
    println!("Pole to pole: {pole_to_pole:.1} km");
}
