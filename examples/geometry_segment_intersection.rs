use algoforge::geometry::segment_intersection::segments_intersect;

fn main() {
    let road_a = ((0.0, 0.0), (10.0, 10.0));
    let road_b = ((0.0, 10.0), (10.0, 0.0));
    let crossing = segments_intersect(road_a.0, road_a.1, road_b.0, road_b.1);
    println!("diagonals cross: {crossing}");

    let fence = ((0.0, 0.0), (4.0, 0.0));
    let post = ((4.0, 0.0), (4.0, 3.0));
    let touching = segments_intersect(fence.0, fence.1, post.0, post.1);
    println!("fence touches post at its end: {touching}");

    let short = ((0.0, 0.0), (1.0, 0.0));
    let far = ((2.0, 0.0), (3.0, 0.0));
    let gap = segments_intersect(short.0, short.1, far.0, far.1);
    println!("collinear with a gap: {gap}");

    let parallel = ((0.0, 1.0), (4.0, 1.0));
    let above = segments_intersect(fence.0, fence.1, parallel.0, parallel.1);
    println!("parallel above fence: {above}");
}
