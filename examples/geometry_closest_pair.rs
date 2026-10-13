use algoforge::geometry::closest_pair::{closest_pair, closest_pair_distance};

fn main() {
    let points = [
        (2.0, 3.0),
        (12.0, 30.0),
        (40.0, 50.0),
        (5.0, 1.0),
        (12.0, 10.0),
        (3.0, 4.0),
    ];
    if let Some((p, q)) = closest_pair(&points) {
        println!("closest pair: {p:?} and {q:?}");
    }
    if let Some(d) = closest_pair_distance(&points) {
        println!("distance: {d:.4}");
    }
    println!("single point: {:?}", closest_pair(&[(1.0, 1.0)]));
}
