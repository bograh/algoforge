use algoforge::collections::kd_tree::KdTree;

fn main() {
    let stops = [
        ("market", [2.0, 3.0]),
        ("library", [7.5, 1.0]),
        ("park", [4.0, 8.0]),
        ("station", [9.0, 6.5]),
        ("harbour", [1.0, 9.5]),
    ];
    let coords: Vec<[f64; 2]> = stops.iter().map(|&(_, p)| p).collect();
    let tree = KdTree::new(coords).expect("coordinates are not NaN");

    let me = [5.0, 5.0];
    if let Some(index) = tree.nearest(me) {
        println!("nearest stop to {me:?}: {}", stops[index].0);
    }
    for index in tree.k_nearest(me, 3) {
        println!("  close by: {}", stops[index].0);
    }

    let (min, max) = ([0.0, 0.0], [5.0, 5.0]);
    let names: Vec<&str> = tree
        .report_in_rect(min, max)
        .into_iter()
        .map(|index| stops[index].0)
        .collect();
    println!("stops inside {min:?}..{max:?}: {names:?}");
    println!("count inside: {}", tree.count_in_rect(min, max));
}
