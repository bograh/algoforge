use algoforge::graph::tree_diameter::{tree_diameter, tree_diameter_length};

fn main() {
    // A tree shaped like a "T": a spine 0-1-2-3 with a branch 1-4-5.
    let adj = vec![
        vec![1],
        vec![0, 2, 4],
        vec![1, 3],
        vec![2],
        vec![1, 5],
        vec![4],
    ];

    if let Some((len, path)) = tree_diameter(&adj) {
        println!("diameter has {len} edges along {path:?}");
    }
    println!("length only: {:?}", tree_diameter_length(&adj));
    println!(
        "disconnected input: {:?}",
        tree_diameter_length(&[vec![1], vec![0], vec![]])
    );
}
