use algoforge::geometry::point::Point;

fn main() {
    let origin = Point::new(0.0, 0.0);
    let p: Point = (3.0, 4.0).into();
    println!("distance from origin to {p:?}: {}", origin.distance(&p));

    let east = Point::new(1.0, 0.0);
    let north = Point::new(0.0, 1.0);
    println!("cross(east, north) = {}", east.cross(&north));
    println!("dot(east, north) = {}", east.dot(&north));

    let moved = p + Point::new(1.0, -1.0) * 2.0;
    println!("p moved by (2, -2): {moved:?}");
    println!(
        "approx equal to (5, 2)? {}",
        moved.approx_eq(&Point::new(5.0, 2.0), 1e-9)
    );
}
