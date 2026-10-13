use algoforge::geometry::polygon_centroid::{point_set_centroid, polygon_centroid};

fn main() {
    let l_shape = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    if let Some((x, y)) = polygon_centroid(&l_shape) {
        println!("L-shape area centroid: ({x:.4}, {y:.4})");
    }

    let clockwise_triangle = [(0.0, 0.0), (0.0, 3.0), (4.0, 0.0)];
    if let Some((x, y)) = polygon_centroid(&clockwise_triangle) {
        println!("clockwise triangle centroid: ({x:.4}, {y:.4})");
    }

    let collinear = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)];
    println!("collinear polygon: {:?}", polygon_centroid(&collinear));

    let cities = [(1.0, 2.0), (4.0, 6.0), (7.0, 1.0)];
    if let Some((x, y)) = point_set_centroid(&cities) {
        println!("mean of points: ({x:.4}, {y:.4})");
    }
}
