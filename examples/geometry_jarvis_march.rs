use algoforge::geometry::jarvis_march::convex_hull;

fn main() {
    let cloud = [
        (1.0, 0.0),
        (4.0, 2.0),
        (3.0, 5.0),
        (0.0, 4.0),
        (-2.0, 2.0),
        (1.0, 2.0),
        (2.0, 3.0),
        (1.0, 0.0),
    ];
    let hull = convex_hull(&cloud);
    println!("input points: {} (including a duplicate)", cloud.len());
    println!("hull vertices: {}", hull.len());
    for (x, y) in &hull {
        println!("  ({x}, {y})");
    }
}
