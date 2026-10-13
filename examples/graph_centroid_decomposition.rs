use algoforge::graph::centroid_decomposition::{centroid_decomposition, centroid_depths};

fn main() {
    // A small tree: 0 is connected to 1 and 2, and each of those has two leaves.
    let adj = vec![
        vec![1, 2],
        vec![0, 3, 4],
        vec![0, 5, 6],
        vec![1],
        vec![1],
        vec![2],
        vec![2],
    ];

    match centroid_decomposition(&adj) {
        Some(parents) => {
            let root = parents.iter().position(Option::is_none);
            println!("centroid tree root: {root:?}");
            println!("parents: {parents:?}");
        }
        None => println!("input is not a tree"),
    }
    println!("depths: {:?}", centroid_depths(&adj));
}
