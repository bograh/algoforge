use algoforge::geometry::point_segment_distance::{
    closest_point_on_segment, point_segment_distance,
};

fn main() {
    let start = (0.0, 0.0);
    let end = (10.0, 0.0);
    for point in [(4.0, 3.0), (-3.0, 4.0), (13.0, -4.0), (5.0, 0.0)] {
        let d = point_segment_distance(point, start, end);
        let (cx, cy) = closest_point_on_segment(point, start, end);
        println!("{point:?}: distance {d:.3}, closest point ({cx:.3}, {cy:.3})");
    }

    let degenerate = point_segment_distance((4.0, 5.0), (1.0, 1.0), (1.0, 1.0));
    println!("zero-length segment distance: {degenerate:.3}");
}
