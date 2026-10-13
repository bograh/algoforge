use algoforge::geometry::shoelace_area::{area, is_counter_clockwise, signed_area};

fn main() {
    let ccw = [(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)];
    println!("rectangle signed area: {}", signed_area(&ccw));
    println!(
        "rectangle counter-clockwise: {}",
        is_counter_clockwise(&ccw)
    );

    let mut cw = ccw;
    cw.reverse();
    println!("reversed signed area: {}", signed_area(&cw));
    println!("reversed unsigned area: {}", area(&cw));

    let l_shape = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        (0.0, 3.0),
    ];
    println!("L-shape area: {}", area(&l_shape));
}
