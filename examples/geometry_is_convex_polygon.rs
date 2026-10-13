use algoforge::geometry::is_convex_polygon::is_convex_polygon;

fn main() {
    let polygons: [(&str, &[(f64, f64)]); 3] = [
        ("square", &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        (
            "arrowhead",
            &[(0.0, 0.0), (2.0, 1.0), (0.0, 2.0), (0.5, 1.0)],
        ),
        (
            "L-shape",
            &[
                (0.0, 0.0),
                (2.0, 0.0),
                (2.0, 1.0),
                (1.0, 1.0),
                (1.0, 2.0),
                (0.0, 2.0),
            ],
        ),
    ];
    for (name, points) in polygons {
        println!("{name:<10} convex: {}", is_convex_polygon(points));
    }
}
