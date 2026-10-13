use algoforge::geometry::rotating_calipers::convex_diameter;

fn main() {
    let hull = [(0.0, 0.0), (4.0, 0.0), (5.0, 2.0), (3.0, 5.0), (0.0, 3.0)];
    match convex_diameter(&hull) {
        Some((p, q)) => {
            let length = (p.0 - q.0).hypot(p.1 - q.1);
            println!("diameter endpoints: {p:?} and {q:?}");
            println!("diameter length: {length:.3}");
        }
        None => println!("need at least two vertices"),
    }
    println!("single vertex: {:?}", convex_diameter(&[(1.0, 1.0)]));
}
