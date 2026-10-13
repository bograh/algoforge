use algoforge::geometry::line_intersection::{line_intersection, segment_intersection};

fn main() {
    match line_intersection((0.0, 0.0), (4.0, 4.0), (0.0, 4.0), (4.0, 0.0)) {
        Some(p) => println!("lines cross at ({:.2}, {:.2})", p.0, p.1),
        None => println!("lines are parallel"),
    }

    let short = segment_intersection((0.0, 0.0), (1.0, 1.0), (0.0, 4.0), (4.0, 0.0));
    println!("segments cross: {}", short.is_some());

    let parallel = line_intersection((0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0));
    println!("parallel lines: {parallel:?}");
}
