use algoforge::geometry::vector_angle::angle_between;

fn main() {
    let pairs = [
        ((1.0, 0.0), (0.0, 1.0)),
        ((1.0, 0.0), (1.0, 1.0)),
        ((1.0, 0.0), (-3.0, 0.0)),
        ((0.0, 0.0), (1.0, 0.0)),
    ];
    for (a, b) in pairs {
        match angle_between(a, b) {
            Some(theta) => println!("{a:?} vs {b:?}: {:.2} degrees", theta.to_degrees()),
            None => println!("{a:?} vs {b:?}: undefined (zero vector)"),
        }
    }
}
