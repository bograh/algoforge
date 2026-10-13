use algoforge::geometry::orientation::{orientation, orientation_with_eps, Orientation};

fn describe(turn: Orientation) -> &'static str {
    match turn {
        Orientation::Clockwise => "clockwise",
        Orientation::CounterClockwise => "counter-clockwise",
        Orientation::Collinear => "collinear",
    }
}

fn main() {
    let a = (0.0, 0.0);
    let b = (4.0, 0.0);

    let left = (4.0, 3.0);
    println!("a -> b -> {left:?}: {}", describe(orientation(a, b, left)));

    let right = (4.0, -3.0);
    println!(
        "a -> b -> {right:?}: {}",
        describe(orientation(a, b, right))
    );

    let on_line = (8.0, 0.0);
    println!(
        "a -> b -> {on_line:?}: {}",
        describe(orientation(a, b, on_line))
    );

    let noisy = (8.0, 1e-12);
    let turn = orientation_with_eps(a, b, noisy, 1e-9);
    println!("with tolerance, a -> b -> {noisy:?}: {}", describe(turn));
}
