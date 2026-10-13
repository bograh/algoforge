use algoforge::geometry::bounding_box::bounding_box;

fn main() {
    let points = [(1.0, 5.0), (-2.0, 3.0), (4.0, -1.0), (0.5, 0.5)];
    match bounding_box(&points) {
        Some(bb) => {
            println!("x: [{}, {}]", bb.min_x, bb.max_x);
            println!("y: [{}, {}]", bb.min_y, bb.max_y);
            println!("origin inside: {}", bb.contains((0.0, 0.0)));
        }
        None => println!("no points"),
    }
    println!("empty input: {:?}", bounding_box(&[]));
}
