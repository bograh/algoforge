use algoforge::geometry::sutherland_hodgman::clip_polygon;

fn main() {
    let subject = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    let clip = [(1.0, 1.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)];
    let clipped = clip_polygon(&subject, &clip);
    println!("clipped polygon has {} vertices:", clipped.len());
    for (x, y) in &clipped {
        println!("  ({x:.1}, {y:.1})");
    }

    let far = [(10.0, 10.0), (11.0, 10.0), (11.0, 11.0)];
    println!(
        "disjoint clip leaves {} vertices",
        clip_polygon(&subject, &far).len()
    );
}
