use algoforge::geometry::minimum_enclosing_circle::minimum_enclosing_circle;

fn main() {
    let sites = [(2.0, 3.0), (7.0, 1.0), (4.0, 8.0), (1.0, 6.0), (5.0, 4.0)];
    match minimum_enclosing_circle(&sites) {
        Some(circle) => {
            println!("center: ({:.3}, {:.3})", circle.center.0, circle.center.1);
            println!("radius: {:.3}", circle.radius);
        }
        None => println!("no points given"),
    }

    let empty: [(f64, f64); 0] = [];
    println!(
        "empty input: {:?}",
        minimum_enclosing_circle(&empty).map(|c| c.radius)
    );
}
