use algoforge::geometry::polygon_perimeter::{polygon_edges, polygon_perimeter};

fn main() {
    let triangle = [(0.0, 0.0), (3.0, 0.0), (0.0, 4.0)];
    for (from, to) in polygon_edges(&triangle) {
        let length = (to.0 - from.0).hypot(to.1 - from.1);
        println!("edge {from:?} -> {to:?}: {length:.3}");
    }
    println!("triangle perimeter: {:.3}", polygon_perimeter(&triangle));

    let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    println!("square perimeter: {:.3}", polygon_perimeter(&square));

    println!("no vertices: {:.3}", polygon_perimeter(&[]));
}
