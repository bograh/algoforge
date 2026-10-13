use algoforge::geometry::monotone_chain_hull::convex_hull;

fn main() {
    let cloud = [
        (0.0, 0.0),
        (5.0, 1.0),
        (6.0, 4.0),
        (3.0, 6.0),
        (-1.0, 3.0),
        (2.0, 2.0),
        (3.0, 3.0),
        (2.0, 0.0),
        (5.0, 1.0),
    ];
    let hull = convex_hull(&cloud);
    println!("input points: {} (including a duplicate)", cloud.len());
    println!("hull vertices: {}", hull.len());
    for (x, y) in &hull {
        println!("  ({x}, {y})");
    }
}
