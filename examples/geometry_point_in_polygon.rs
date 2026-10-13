use algoforge::geometry::point_in_polygon::point_in_polygon;

fn main() {
    let fence = [(0.0, 0.0), (6.0, 0.0), (6.0, 4.0), (3.0, 2.0), (0.0, 4.0)];
    let queries = [
        ("meadow", (1.0, 1.0)),
        ("in the V notch", (3.0, 3.5)),
        ("outside", (7.0, 1.0)),
        ("on the fence line", (6.0, 2.0)),
    ];
    for (label, point) in queries {
        let inside = point_in_polygon(point, &fence);
        println!("{label:>18} {point:?}: inside = {inside}");
    }
}
