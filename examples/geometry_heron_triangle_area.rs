use algoforge::geometry::heron_triangle_area::heron_area;

fn main() {
    let triangles = [(3.0, 4.0, 5.0), (2.0, 2.0, 2.0), (1.0, 1.0, 3.0)];
    for (a, b, c) in triangles {
        match heron_area(a, b, c) {
            Some(area) => println!("sides {a}, {b}, {c}: area {area:.4}"),
            None => println!("sides {a}, {b}, {c}: not a triangle"),
        }
    }
}
