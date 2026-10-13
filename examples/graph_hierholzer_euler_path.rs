use algoforge::graph::hierholzer_euler_path::{euler_circuit, euler_path};

fn main() {
    // A delivery route where every road is driven exactly once.
    let roads = vec![vec![1], vec![2, 3], vec![0], vec![0]];
    match euler_path(&roads) {
        Some(route) => println!("route: {route:?}"),
        None => println!("no route covers every road"),
    }
    println!("closed tour: {:?}", euler_circuit(&roads));
}
